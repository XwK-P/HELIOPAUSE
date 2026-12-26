//! Tests in `conformance/` measure and never judge (conformance/register/README.md). This reads their code.

use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, ExprBinary, ExprCall, ExprMethodCall, Lit, Macro, Pat, Token, UseRename};

use crate::files;
use crate::register::{FOLDER, rows};

const ESCAPE: &str = "// not a limit:";
/// Keys that hold a limit in a TOML file.
const KEYS: [&str; 7] = ["within", "within_percent", "within_factor", "tolerance", "limit", "at_least", "at_most"];
/// Test code we can't read. Every test is Rust.
const SCRIPTS: [&str; 9] = ["py", "sh", "js", "ts", "lua", "rb", "pl", "ps1", "bat"];
/// The same comparisons, written as calls.
const COMPARING: [&str; 5] = ["lt", "le", "gt", "ge", "partial_cmp"];
const CUTTING: [&str; 3] = ["min", "max", "clamp"];

pub fn check() -> Vec<String> {
    let known: Vec<String> = match rows::read() {
        Ok(rows) => rows.into_iter().map(|p| p.row.id).collect(),
        Err(e) => return vec![e],
    };
    match reports() {
        Ok(read) => {
            let unknown = read.calls.iter().filter(|c| !known.contains(&c.id));
            let unknown: Vec<String> = unknown.map(|c| format!("{}:{}: {} has no row in the register", c.file, c.line, c.id)).collect();
            read.problems.into_iter().chain(unknown).collect()
        }
        Err(e) => vec![e],
    }
}

/// One `report` in a test.
pub struct Call {
    pub file: String,
    pub line: usize,
    pub id: String,
}

#[derive(Default)]
pub struct Reports {
    pub calls: Vec<Call>,
    pub problems: Vec<String>,
}

pub fn reports() -> Result<Reports, String> {
    let mut all = Reports::default();
    let ours = format!("{FOLDER}/");
    for path in files::below("conformance").map_err(|e| format!("conformance: {e}"))? {
        if path.starts_with(&ours) {
            continue;
        }
        match files::extension(&path) {
            "rs" => all.add(&path, &files::read(&path)?),
            "toml" => all.problems.extend(keys(&path, &files::read(&path)?)),
            e if SCRIPTS.contains(&e) => all.problems.push(format!("{path}: tests are written in Rust, so that their limits can be found")),
            _ => {}
        }
    }
    Ok(all)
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
    fn add(&mut self, path: &str, text: &str) {
        match syn::parse_file(text) {
            Ok(file) => {
                let mut reader = Reader { path, lines: text.lines().collect(), out: self };
                reader.visit_file(&file);
            }
            Err(e) => self.problems.push(format!("{path}:{}: {e}", e.span().start().line)),
        }
    }
}

struct Reader<'a> {
    path: &'a str,
    lines: Vec<&'a str>,
    out: &'a mut Reports,
}

impl Reader<'_> {
    fn refuse(&mut self, span: Span, what: &str) {
        self.out.problems.push(format!("{}:{}: {what}", self.path, span.start().line));
    }

    /// Refuses unless a comment on this line, or alone on the line above, says why it is not a limit.
    fn refuse_unless_told(&mut self, span: Span, what: &str) {
        let line = span.start().line;
        let told = |text: &str| text.split_once(ESCAPE).is_some_and(|(_, why)| !why.trim().is_empty());
        let here = line.checked_sub(1).and_then(|i| self.lines.get(i)).is_some_and(|l| told(l));
        let above = line.checked_sub(2).and_then(|i| self.lines.get(i)).is_some_and(|l| l.trim_start().starts_with(ESCAPE) && told(l));
        if !here && !above {
            self.refuse(span, &format!("{what}. Report the value and let the register judge it, or say `{ESCAPE} why`"));
        }
    }

    fn report(&mut self, call: &ExprCall) {
        let args: Vec<&Expr> = call.args.iter().collect();
        let [id, _, value] = args[..] else { return self.refuse(call.span(), "report takes an id, a quantity and a value") };
        match literal(id) {
            Some(Lit::Str(id)) => self.out.calls.push(Call { file: self.path.to_owned(), line: call.span().start().line, id: id.value() }),
            _ => self.refuse(call.span(), "the id of a report has to be written out, so that it can be found"),
        }
        if constant(value) {
            self.refuse(call.span(), "this reports a value that is written out and not measured");
        }
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_expr_binary(&mut self, e: &'ast ExprBinary) {
        let decimal = |e: &Expr| matches!(literal(e), Some(Lit::Float(_)));
        match e.op {
            BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_) => self.refuse_unless_told(e.span(), "this compares sizes"),
            BinOp::Eq(_) | BinOp::Ne(_) if decimal(&e.left) || decimal(&e.right) => self.refuse_unless_told(e.span(), "this compares with a number"),
            _ => {}
        }
        visit::visit_expr_binary(self, e);
    }

    fn visit_expr_method_call(&mut self, e: &'ast ExprMethodCall) {
        let name = e.method.to_string();
        let range = matches!(bare(&e.receiver), Expr::Range(_));
        if COMPARING.contains(&name.as_str()) || name == "contains" && range {
            self.refuse_unless_told(e.span(), "this compares sizes");
        } else if CUTTING.contains(&name.as_str()) && e.args.iter().any(constant) {
            self.refuse_unless_told(e.span(), "this cuts a value off at a number");
        }
        visit::visit_expr_method_call(self, e);
    }

    fn visit_expr_call(&mut self, e: &'ast ExprCall) {
        if let Expr::Path(path) = bare(&e.func)
            && let Some(last) = path.path.segments.last()
        {
            let name = last.ident.to_string();
            if name == "report" {
                self.report(e);
            } else if CUTTING.contains(&name.as_str()) && e.args.iter().any(constant) {
                self.refuse_unless_told(e.span(), "this cuts a value off at a number");
            } else if COMPARING.contains(&name.as_str()) {
                self.refuse_unless_told(e.span(), "this compares sizes");
            }
        }
        visit::visit_expr_call(self, e);
    }

    fn visit_pat(&mut self, p: &'ast Pat) {
        if matches!(p, Pat::Range(_)) {
            self.refuse_unless_told(p.span(), "this compares with a range");
        }
        visit::visit_pat(self, p);
    }

    fn visit_use_rename(&mut self, u: &'ast UseRename) {
        if u.ident == "report" || u.ident == "conformance_register" {
            self.refuse(u.span(), "report keeps its own name, so that it can be found");
        }
    }

    fn visit_macro(&mut self, m: &'ast Macro) {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        if name.starts_with("assert") || name.starts_with("debug_assert") {
            return self.refuse(m.span(), "a test here reports and does not assert");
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
        } else if m.tokens.clone().into_iter().any(|t| matches!(t, proc_macro2::TokenTree::Ident(i) if i == "report")) {
            self.refuse(m.span(), "a report inside this macro can't be read");
        }
    }

    fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
        if a.path().is_ident("ignore") {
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

/// An expression without the brackets around it.
fn bare(e: &Expr) -> &Expr {
    match e {
        Expr::Paren(inner) => bare(&inner.expr),
        Expr::Group(inner) => bare(&inner.expr),
        Expr::Reference(inner) => bare(&inner.expr),
        _ => e,
    }
}

fn literal(e: &Expr) -> Option<&Lit> {
    match bare(e) {
        Expr::Lit(e) => Some(&e.lit),
        Expr::Unary(e) => literal(&e.expr),
        Expr::Cast(e) => literal(&e.expr),
        _ => None,
    }
}

/// Whether an expression is made of written-out numbers alone.
fn constant(e: &Expr) -> bool {
    match bare(e) {
        Expr::Binary(e) => constant(&e.left) && constant(&e.right),
        Expr::Unary(e) => constant(&e.expr),
        Expr::Cast(e) => constant(&e.expr),
        Expr::Lit(e) => matches!(e.lit, Lit::Float(_) | Lit::Int(_) | Lit::Bool(_)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(body: &str) -> Reports {
        let mut reports = Reports::default();
        reports.add("t.rs", &format!("fn t() {{\n{body}\n}}"));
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
        ] {
            assert_eq!(read(body).problems.len().min(1), 1, "{body}");
        }
    }

    #[test]
    fn leaves_measuring_alone() {
        let reports = read(
            "let worst = all.iter().copied().fold(0.0, f64::max);\n\
             while t < end { t += 1.0; } // not a limit: steers the run\n\
             // not a limit: skips the ends\n\
             if i > 0 { a(); }\n\
             if name == \"x\" && n == 3 { b(); }\n\
             report(\"ABC-V1\", \"worst\", worst);\n\
             conformance_register::report(\"ABC-V2\", \"count\", list.len() as f64);",
        );
        assert!(reports.problems.is_empty(), "{:?}", reports.problems);
        assert_eq!(reports.calls.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["ABC-V1", "ABC-V2"]);
        assert_eq!(keys("a.toml", "[[step]]\nat = 3\ntolerance = 2"), ["a.toml: the key tolerance is a limit, which belongs in the register"]);
    }
}
