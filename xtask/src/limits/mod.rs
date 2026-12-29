//! Tests in `conformance/` measure and never judge (conformance/register/README.md). This reads their code.

mod names;

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;

use conformance_register::{Row, State, Venue};
use proc_macro2::{Span, TokenStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, ExprBinary, ExprCall, ExprMethodCall, Lit, Macro, Pat, Token, UseRename};

use crate::comments::{self, Comment};
use crate::files;
use crate::register::rows::{self, Placed};
use crate::register::{FOLDER, simulation};
use crate::syntax::words;
use names::{Meaning, Names};

const ESCAPE: &str = "not a limit:";
/// Keys that hold a limit in a TOML file.
const KEYS: [&str; 7] = ["within", "within_percent", "within_factor", "tolerance", "limit", "at_least", "at_most"];
/// Test code we can't read. Every test is Rust.
const SCRIPTS: [&str; 9] = ["py", "sh", "js", "ts", "lua", "rb", "pl", "ps1", "bat"];
/// The same comparisons, written as calls.
const COMPARING: [&str; 14] =
    ["lt", "le", "gt", "ge", "partial_cmp", "is_lt", "is_le", "is_gt", "is_ge", "is_negative", "is_positive", "is_sign_negative", "is_sign_positive", "signum"];
/// Parts of the names that crates for comparing numbers use.
const CLOSE: [&str; 3] = ["abs_diff_eq", "relative_eq", "ulps_eq"];
const EQUAL: [&str; 2] = ["eq", "ne"];
const CUTTING: [&str; 7] = ["min", "max", "clamp", "min_by", "max_by", "min_by_key", "max_by_key"];
/// They put something in the place of a value that isn't there.
const STANDING_IN: [&str; 6] = ["unwrap_or", "unwrap_or_else", "map_or", "map_or_else", "or", "or_else"];
/// They keep some of a list, and what they ask a value when they leave out the ones that failed.
const KEEPING: [&str; 8] = ["filter", "filter_map", "flat_map", "retain", "partition", "take_while", "skip_while", "map_while"];
const SOUND: [&str; 9] = ["ok", "is_ok", "is_err", "is_some", "is_none", "is_finite", "is_nan", "is_infinite", "is_normal"];
const ROUNDING: [&str; 4] = ["round", "floor", "ceil", "trunc"];
const LEFT_OUT: &str = "this can leave out a run that failed. Let it give f64::NAN, which conformance_register::largest and smallest hand on";

/// Where not every machine can measure by itself. A row of another venue that nobody measures shows when the tests run.
const ELSEWHERE: [Venue; 3] = [Venue::SoftwareGraphics, Venue::GraphicsCard, Venue::SeveralMachines];

/// Nobody misses the report of a row whose venue is a design script when it stops coming, so no test may report one.
pub fn by_script(row: &Placed) -> String {
    let advice = if row.file == simulation::FILE {
        "Change Venue in its table, then run: cargo xtask register --write"
    } else {
        "Give the row the venue where this test runs"
    };
    format!("its row says that a design script measured it. {advice}")
}

pub fn check() -> Vec<String> {
    let rows = match rows::read() {
        Ok(rows) => rows,
        Err(e) => return vec![e],
    };
    match reports() {
        Ok(read) => {
            let lost = rows
                .iter()
                .filter(|p| p.row.state != State::Target && ELSEWHERE.contains(&p.row.venue) && !read.calls.iter().any(|c| !c.excuse && c.is_about(&p.row)));
            let lost: Vec<String> = lost.map(|p| format!("{}: no test reports it any more, and it is no target", p.name())).collect();
            let wrong = read.calls.iter().filter_map(|c| {
                let name = format!("{}:{}: {}{}", c.file, c.line, c.id, c.quantity.as_ref().map(|q| format!(", \"{q}\"")).unwrap_or_default());
                let its: Vec<&Placed> = rows.iter().filter(|p| c.is_about(&p.row)).collect();
                match &its[..] {
                    [] => Some(format!("{name} has no row in the register")),
                    _ if c.excuse => (!its.iter().any(|p| ELSEWHERE.contains(&p.row.venue))).then(|| {
                        format!("{name}: not_here is for a row whose venue is software graphics, graphics card or several machines, and its row has another")
                    }),
                    [first, ..] if its.iter().all(|p| p.row.venue == Venue::DesignScript) => Some(format!("{name}: {}", by_script(first))),
                    _ => None,
                }
            });
            let wrong: Vec<String> = wrong.collect();
            read.problems.into_iter().chain(wrong).chain(lost).collect()
        }
        Err(e) => vec![e],
    }
}

/// One `report` or `not_here` in a test.
pub struct Call {
    pub file: String,
    pub line: usize,
    pub id: String,
    /// None if it is not written out in the call.
    pub quantity: Option<String>,
    /// Whether it says that this machine can't measure it.
    pub excuse: bool,
}

impl Call {
    /// Whether it names a row, as far as the code shows.
    pub fn is_about(&self, row: &Row) -> bool {
        self.id == row.id && self.quantity.as_ref().is_none_or(|q| *q == row.quantity)
    }
}

#[derive(Default)]
pub struct Reports {
    pub calls: Vec<Call>,
    pub problems: Vec<String>,
}

pub fn reports() -> Result<Reports, String> {
    let mut all = Reports::default();
    let ours = format!("{FOLDER}/");
    let mut crates: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for path in files::below("conformance").map_err(|e| format!("conformance: {e}"))? {
        if path.starts_with(&ours) {
            continue;
        }
        match files::extension(&path) {
            "rs" => {
                let folder = path.split('/').nth(1).unwrap_or_default().to_owned();
                let text = files::read(&path)?;
                crates.entry(folder).or_default().push((path, text));
            }
            "toml" => {
                let text = files::read(&path)?;
                all.problems.extend(keys(&path, &text));
                all.problems.extend(misnamed(&path, &text));
            }
            e if SCRIPTS.contains(&e) || is_script(&path) => all.problems.push(format!("{path}: tests are written in Rust, so that their limits can be found")),
            _ => {}
        }
    }
    crates.values().for_each(|files| all.add(files));
    Ok(all)
}

/// Whether a file says which program runs it.
fn is_script(path: &str) -> bool {
    let mut start = [0; 2];
    fs::File::open(path).and_then(|mut f| f.read_exact(&mut start)).is_ok() && &start == b"#!"
}

/// `cargo xtask conform` finds a test crate by its folder.
fn misnamed(path: &str, text: &str) -> Option<String> {
    let folder = path.strip_prefix("conformance/")?.strip_suffix("/Cargo.toml").filter(|f| !f.contains('/'))?;
    let manifest: toml::Table = toml::from_str(text).ok()?;
    let name = manifest.get("package")?.get("name")?.as_str()?;
    (name != format!("conformance-{folder}")).then(|| format!("{path}: the package {name} has to be named conformance-{folder}, after its folder"))
}

fn keys(path: &str, text: &str) -> Vec<String> {
    fn walk(value: &toml::Value, found: &mut Vec<String>) {
        match value {
            toml::Value::Table(table) => {
                found.extend(table.keys().filter(|k| KEYS.contains(&k.as_str())).cloned());
                table.values().for_each(|v| walk(v, found));
            }
            toml::Value::Array(all) => all.iter().for_each(|v| walk(v, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    match toml::from_str(text) {
        Ok(table) => walk(&toml::Value::Table(table), &mut found),
        Err(e) => return vec![format!("{path}: {e}")],
    }
    found.into_iter().map(|key| format!("{path}: the key {key} is a limit, which belongs in the register")).collect()
}

impl Reports {
    /// Reads the files of one test crate, each a path and its text.
    fn add(&mut self, files: &[(String, String)]) {
        let mut read = Vec::new();
        for (path, text) in files {
            match syn::parse_file(text) {
                Ok(file) => read.push((path, text, file)),
                Err(e) => self.problems.push(format!("{path}:{}: {e}", e.span().start().line)),
            }
        }
        let shared = Names::of_crate(read.iter().map(|(_, _, file)| file));
        for (path, text, file) in &read {
            let mut reader = Reader { path, comments: comments::lines(path, text), names: shared.and_of(file), out: self };
            reader.visit_file(file);
        }
    }
}

struct Reader<'a> {
    path: &'a str,
    comments: Vec<Comment>,
    names: Names,
    out: &'a mut Reports,
}

impl Reader<'_> {
    fn refuse(&mut self, span: Span, what: &str) {
        self.out.problems.push(format!("{}:{}: {what}", self.path, span.start().line));
    }

    /// Refuses unless a comment on this line, or alone on the line above, says why it is not a limit.
    fn refuse_unless_told(&mut self, span: Span, what: &str) {
        let line = span.start().line;
        let near = |c: &&Comment| c.line == line || c.alone && c.line + 1 == line;
        let told = |c: &Comment| c.text.strip_prefix(ESCAPE).is_some_and(|why| !why.trim().is_empty());
        if !self.comments.iter().filter(near).any(told) {
            self.refuse(span, &format!("{what}. Report the value and let the register judge it, or say `// {ESCAPE} why`"));
        }
    }

    fn report(&mut self, call: &ExprCall, excuse: bool) {
        let args: Vec<&Expr> = call.args.iter().collect();
        let [id, quantity, value] = args[..] else { return self.refuse(call.span(), "report takes an id, a quantity and a value") };
        let text = |e: &Expr| if let Some(Lit::Str(s)) = names::literal(e) { Some(s.value()) } else { None };
        match text(id) {
            Some(id) => self.out.calls.push(Call { file: self.path.to_owned(), line: call.span().start().line, id, quantity: text(quantity), excuse }),
            None => self.refuse(call.span(), "the id of a report has to be written out, so that it can be found"),
        }
        if !excuse && self.names.constant(value) {
            self.refuse(call.span(), "this reports a value that is written out and not measured");
        }
    }
}

impl Reader<'_> {
    /// Looks at a call by the name of what is called.
    fn call(&mut self, span: Span, name: &str, on: Option<&Expr>, args: &[&Expr]) {
        let values: Vec<&Expr> = args.iter().copied().chain(on).collect();
        let number = |e: &Expr| self.names.constant(e) && !matches!(names::literal(e), Some(Lit::Bool(_)));
        let number = |e: &Expr| number(names::inside(e));
        let what = match name {
            _ if COMPARING.contains(&name) => "this compares sizes",
            _ if CLOSE.iter().any(|c| name.contains(c)) => "this compares with a tolerance",
            _ if EQUAL.contains(&name) && self.names.any_decimal(values.iter().copied()) => "this compares with a number",
            // A list has `min` and `max` too, without a second value.
            _ if CUTTING.contains(&name) && values.len() > 1 => {
                "this can cut a value off, and passes over one that is not a number. For the best or worst of several there is conformance_register::largest or smallest"
            }
            "flatten" => LEFT_OUT,
            _ if KEEPING.contains(&name) && args.iter().any(|a| asks(a, &SOUND)) => LEFT_OUT,
            _ if ROUNDING.contains(&name) => "this rounds, and what it takes away is not seen",
            "unwrap_or_default" => "a measurement that failed counts as zero here",
            _ if STANDING_IN.contains(&name) && values.iter().any(|v| number(v)) => "a measurement that failed counts as a number here",
            _ => return,
        };
        self.refuse_unless_told(span, what);
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_expr_binary(&mut self, e: &'ast ExprBinary) {
        match e.op {
            BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_) => self.refuse_unless_told(e.span(), "this compares sizes"),
            BinOp::Eq(_) | BinOp::Ne(_) if self.names.any_decimal([&*e.left, &*e.right]) => self.refuse_unless_told(e.span(), "this compares with a number"),
            _ => {}
        }
        visit::visit_expr_binary(self, e);
    }

    fn visit_expr_method_call(&mut self, e: &'ast ExprMethodCall) {
        let name = e.method.to_string();
        if name == "contains" && self.names.meaning(&e.receiver) == Meaning::Range {
            self.refuse_unless_told(e.method.span(), "this compares sizes");
        } else {
            // In a chain over several lines, the line with the name counts.
            self.call(e.method.span(), &name, Some(&e.receiver), &e.args.iter().collect::<Vec<_>>());
        }
        visit::visit_expr_method_call(self, e);
    }

    fn visit_expr_call(&mut self, e: &'ast ExprCall) {
        let Expr::Path(path) = names::bare(&e.func) else { return visit::visit_expr_call(self, e) };
        let name = path.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        // With other than three words it is a function of the test's own that has the same name.
        let excuse = name == "not_here" && e.args.len() == 3;
        if excuse || name == "report" {
            self.report(e, excuse);
        } else {
            self.call(e.span(), &name, None, &e.args.iter().collect::<Vec<_>>());
        }
        e.args.iter().for_each(|a| self.visit_expr(a));
    }

    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        let name = e.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        // Called, it is seen elsewhere. Here it is handed on, unless the test has a value of that name.
        if ["max", "min"].contains(&name.as_str()) && (e.path.segments.len() > 1 || !self.names.is_given(&name)) {
            let better = if name == "max" { "largest" } else { "smallest" };
            self.refuse_unless_told(
                e.span(),
                &format!("{name} passes over a value that is not a number, so a broken run looks good. Use conformance_register::{better}"),
            );
        }
    }

    fn visit_pat(&mut self, p: &'ast Pat) {
        if matches!(p, Pat::Range(_)) {
            self.refuse_unless_told(p.span(), "this compares with a range");
        }
        visit::visit_pat(self, p);
    }

    fn visit_use_rename(&mut self, u: &'ast UseRename) {
        if ["report", "not_here", "conformance_register"].iter().any(|own| u.ident == own) {
            self.refuse(u.span(), &format!("{} keeps its own name, so that it can be found", u.ident));
        }
    }

    fn visit_macro(&mut self, m: &'ast Macro) {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        if name.starts_with("assert") || name.starts_with("debug_assert") {
            return self.refuse(m.span(), "a test here reports and does not assert");
        }
        if CLOSE.iter().any(|c| name.contains(c)) {
            return self.refuse_unless_told(m.span(), "this compares with a tolerance");
        }
        if name == "matches"
            && let Ok((value, pattern, guard)) = m.parse_body_with(matched)
        {
            self.visit_expr(&value);
            self.visit_pat(&pattern);
            return guard.iter().for_each(|g| self.visit_expr(g));
        }
        // What stands in a macro is only words to the parser. Most macros hold a list of expressions.
        if let Ok(inner) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            inner.iter().for_each(|e| self.visit_expr(e));
        } else if let Ok(block) = m.parse_body_with(syn::Block::parse_within) {
            block.iter().for_each(|s| self.visit_stmt(s));
        } else if judges(&m.tokens) {
            self.refuse(m.span(), "this macro reports, asserts or compares in a form that can't be read. Write it without the macro");
        }
    }

    fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
        let hidden = a.path().is_ident("cfg_attr") && a.meta.require_list().is_ok_and(|l| words(&l.tokens).iter().any(|w| w == "ignore"));
        if a.path().is_ident("ignore") || hidden {
            self.refuse(a.span(), "an ignored test measures nothing");
        }
    }
}

/// What stands in a `matches!`: a value, a pattern and perhaps a condition.
fn matched(input: syn::parse::ParseStream<'_>) -> syn::Result<(Expr, Pat, Option<Expr>)> {
    let value = input.parse()?;
    input.parse::<Token![,]>()?;
    let pattern = Pat::parse_multi_with_leading_vert(input)?;
    let guard = if input.parse::<Option<Token![if]>>()?.is_some() { Some(input.parse()?) } else { None };
    input.parse::<Option<Token![,]>>()?;
    Ok((value, pattern, guard))
}

/// Whether one of these names stands in an expression.
fn asks(e: &Expr, names: &[&str]) -> bool {
    struct Search<'n>(&'n [&'n str], bool);
    impl<'ast> Visit<'ast> for Search<'_> {
        fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
            self.1 |= self.0.iter().any(|name| i == name);
        }
    }
    let mut search = Search(names, false);
    search.visit_expr(e);
    search.1
}

fn judges(tokens: &TokenStream) -> bool {
    let doubtful = |w: &String| w.contains("assert") || ["report", "<", ">", "<=", ">=", "ignore"].contains(&w.as_str());
    words(tokens).iter().any(|w| doubtful(w) || COMPARING.contains(&w.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(body: &str) -> Reports {
        let mut reports = Reports::default();
        reports.add(&[
            ("t.rs".into(), format!("fn t() {{\n{body}\n}}")),
            ("lib.rs".into(), "pub const MOST: f64 = 9.0;\nmod m { pub fn most() -> f64 { MOST } }".into()),
        ]);
        reports
    }

    #[test]
    fn finds_limits_however_they_are_written() {
        for body in [
            "if e < 3.0 { a(); }",
            "assert!(e.is_ok());",
            "debug_assert_eq!(a, b);",
            "let ok = (0.87..=0.93).contains(&e);",
            "report(\"ABC-V1\", \"q\", e.min(9.0));",
            "report(\"ABC-V1\", \"q\", f64::clamp(e, 0.0, 1.0));",
            "report(\"ABC-V1\", \"q\", -(0.0));",
            "report(\"ABC-V1\", \"q\", f64::from(u8::from(e <= limit)));",
            "report(id, \"q\", e);",
            "let ok = e == 1.0;",
            "let ok = matches!(e, 0.0..=1.0);",
            "let ok = matches!(e, Some(0.0..=1.0) if true);",
            "match e { 0.0..=1.0 => a(), _ => b() }",
            "println!(\"{}\", e > 3.0);",
            "let ok = e.partial_cmp(&3.0);",
            "use conformance_register::report as say;",
            "#[ignore] fn u() {}",
            "// not a limit:\nif e < 3.0 { a(); }",
            "every! { report => 3 }",
            "macro_rules! m { ($a:expr) => { assert!($a) } }",
            "let v = 0.0; report(\"ABC-V1\", \"q\", v);",
            "const MOST: f64 = 3.0; report(\"ABC-V1\", \"q\", e.min(MOST));",
            "let a = 0.0; let b = a; report(\"ABC-V1\", \"q\", b);",
            "const HALF: f64 = 0.5; let ok = e == HALF;",
            "let ok = e.eq(&0.5);",
            "report(\"ABC-V1\", \"q\", e.min(probe::MOST));",
            "let ok = e.total_cmp(&3.0).is_gt();",
            "let ok = a.abs_diff_eq(&b, step);",
            "let ok = relative_eq!(a, b, epsilon = step);",
            "let ok = (e * 1000.0).round() == (f * 1000.0).round();",
            "let v = measure().unwrap_or(0.0);",
            "let v = Option::unwrap_or(measure(), 0.0);",
            "let v = measure().or(Some(0.0));",
            "let v = measure().unwrap_or(f64::INFINITY);",
            "let v = measure().map_or_else(|| 0.0, f64::abs);",
            "let ok = (n - 5).is_positive();",
            "worst = worst.max(e);",
            "report(\"ABC-V1\", \"q\", most());",
            "use lib::MOST as END; report(\"ABC-V1\", \"q\", END);",
            "let v = measure().unwrap_or_else(|| 0.0);",
            "let v = measure().unwrap_or_default();",
            "let worst = all.iter().copied().fold(0.0, f64::max);",
            "let worst = all.iter().copied().fold(0, max);",
            "let worst = all.iter().copied().max_by(f64::total_cmp);",
            "let r = 0.0..1.0; let ok = r.contains(&e);",
            "let all: Vec<f64> = seeds.filter_map(|n| run(n).ok()).collect();",
            "let all: Vec<f64> = seeds.map(run).filter_map(Result::ok).collect();",
            "let all: Vec<f64> = seeds.map(run).flatten().collect();",
            "all.retain(|v| v.is_finite());",
            "// not a limit: axes\nlet v = all\n.map(run)\n.flatten();",
            "let all: Vec<f64> = seeds.map(run).filter(|v| !v.is_nan()).collect();",
            "let e = (\"// not a limit: no\", a < b);",
        ] {
            assert_eq!(read(body).problems.len().min(1), 1, "{body}");
        }
    }

    #[test]
    fn leaves_measuring_alone() {
        let reports = read(
            "let worst = conformance_register::largest(all); all.sort_by(f64::total_cmp);\n\
             report(\"ABC-V1\", \"in one call\", drift(&Orbit::circular(400e3), 86_400.0));\n\
             report(\"ABC-V1\", \"in a chain\", Tank::filled(0.9).drain_for(30.0).pressure());\n\
             let known = names.get(0).copied().unwrap_or(\"none\").is_empty() || flag.unwrap_or(false);\n\
             let (mut most, start) = (0.0, 0.0); let e = 0.0; let e = f(e); report(\"ABC-V1\", \"most\", f(most)); let far = all.iter().max(); let max = far; f(max); report(\"ABC-V1\", \"in a type of ours\", Kelvin::from(300.0).radiated()); let v = measure().unwrap_or(f64::NAN);\n\
             macro_rules! m { ($a:expr) => { f($a) } }\n\
             while t < end { t += 1.0; } // not a limit: steers the run\n\
             // not a limit: skips the ends\n\
             if i > 0 { a(); }\n\
             if name == \"x\" && n == 3 { b(); }\n\
             let axes = all\n.map(run)\n.flatten() // not a limit: three axes\n.count(); let rows = load(file).ok().map(rows).filter(|r| r.name == \"x\");\n\
             let odd = seeds.filter(|n| n % 2 == 1).filter_map(name); if first.is_nan() { panic!(); }\n\
             report(\"ABC-V1\", \"worst\", worst);\n\
             conformance_register::report(\"ABC-V2\", \"count\", list.len() as f64);",
        );
        assert!(reports.problems.is_empty(), "{:?}", reports.problems);
        assert_eq!(reports.calls.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["ABC-V1", "ABC-V1", "ABC-V1", "ABC-V1", "ABC-V1", "ABC-V2"]);
        assert_eq!(keys("a.toml", "[[step]]\nat = 3\ntolerance = 2"), ["a.toml: the key tolerance is a limit, which belongs in the register"]);
        let named = |name: &str| misnamed("conformance/orbits/Cargo.toml", &format!("[package]\nname = \"{name}\""));
        assert!(named("conformance-orbits").is_none() && named("conformance-orbit").is_some());
    }
}
