//! Runs the acceptance tests in `conformance/` and judges what they report by the register.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use conformance_register::{REPORTS, Venue, Verdict, judge};

use crate::register::rows::{self, Placed};
use crate::{files, limits};

const OUT: &str = "out/conformance";
/// Where this machine can always measure. The others need a graphics card or its software stand-in.
const HERE: [Venue; 2] = [Venue::ComponentTest, Venue::HeadlessMission];

/// Runs the tests of the ids named, or all. `settle` also sets targets that pass to passing.
pub fn run(only: &[&str], settle: bool) -> bool {
    match conform(only, settle) {
        Ok(passed) => passed,
        Err(e) => {
            eprintln!("{e}");
            false
        }
    }
}

fn conform(only: &[&str], settle: bool) -> Result<bool, String> {
    let rows: Vec<Placed> = rows::read()?.into_iter().filter(|p| only.is_empty() || only.contains(&p.row.id.as_str())).collect();
    if let Some(id) = only.iter().find(|id| !rows.iter().any(|p| p.row.id == **id)) {
        return Err(format!("{id} has no row in the register"));
    }
    let (values, said) = measure(only)?;
    let mut broken = 0;
    let mut first = Vec::new();
    let mut not_yet = 0;
    for placed in &rows {
        let row = &placed.row;
        let of_row = values.get(&(row.id.clone(), row.quantity.clone())).map(Vec::as_slice).unwrap_or_default();
        let line = |word: &str, text: &str| format!("{word}  {}, {}: {text}", row.id, row.quantity);
        match judge(row, of_row, HERE.contains(&row.venue)) {
            Verdict::Holds(text) => println!("{}", line("pass", &text)),
            Verdict::FirstPass(text) => {
                println!("{}", line("pass", &format!("{text}. For the first time")));
                first.push(placed);
            }
            Verdict::NotYet(text) => {
                not_yet += 1;
                if !only.is_empty() || !of_row.is_empty() {
                    println!("{}", line("not yet", &text));
                }
            }
            Verdict::Broken(text) => {
                broken += 1;
                println!("{}", line("FAIL", &text));
            }
        }
    }
    let unknown = values
        .keys()
        .filter(|(id, quantity)| (only.is_empty() || only.contains(&id.as_str())) && !rows.iter().any(|p| (&p.row.id, &p.row.quantity) == (id, quantity)));
    for (id, quantity) in unknown {
        broken += 1;
        println!("FAIL  {id}, {quantity}: reported, and has no row in the register");
    }
    println!("rows: {}, {broken} broken, {not_yet} targets not met yet, {} passed for the first time", rows.len(), first.len());
    if broken > 0 {
        eprintln!("{said}");
    }
    if settle {
        first.iter().try_for_each(|p| set_passing(p))?;
    } else if !first.is_empty() {
        println!("To set them to passing, in a change of its own: cargo xtask conform --settle");
    }
    Ok(broken == 0)
}

type Values = BTreeMap<(String, String), Vec<f64>>;

/// Runs the test crates that report the wanted ids. Gives the values and what the tests printed.
fn measure(only: &[&str]) -> Result<(Values, String), String> {
    let calls = limits::reports()?.calls;
    let wanted = calls.iter().filter(|c| only.is_empty() || only.contains(&c.id.as_str()));
    let crates: BTreeSet<String> = wanted.filter_map(|c| c.file.split('/').nth(1)).map(|folder| format!("conformance-{folder}")).collect();
    if crates.is_empty() {
        return Ok((Values::new(), String::new()));
    }
    fs::create_dir_all(OUT).map_err(|e| format!("{OUT}: {e}"))?;
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let reports = here.join(OUT).join("reports.jsonl");
    fs::write(&reports, "").map_err(|e| format!("{}: {e}", reports.display()))?;

    let packages: Vec<&str> = crates.iter().flat_map(|name| ["--package", name]).collect();
    let mut build = Command::new("cargo");
    build.args(["test", "--locked", "--quiet", "--no-run"]).args(&packages);
    let built = build.output().map_err(|e| format!("cargo: {e}"))?;
    if !built.status.success() {
        return Err(format!("the acceptance tests don't build:\n{}", String::from_utf8_lossy(&built.stderr)));
    }
    // A test that panics has measured nothing, which `judge` sees. So the exit code says nothing new.
    let mut tests = Command::new("cargo");
    tests.args(["test", "--locked", "--quiet", "--no-fail-fast"]).args(&packages).env(REPORTS, &reports);
    let ran = tests.env("XTASK", std::env::current_exe().map_err(|e| e.to_string())?).output().map_err(|e| format!("cargo: {e}"))?;
    let mut values = Values::new();
    for r in conformance_register::read_reports(&files::read(&reports.to_string_lossy())?)? {
        values.entry((r.id, r.quantity)).or_default().push(r.value.unwrap_or(f64::NAN));
    }
    Ok((values, format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr))))
}

fn set_passing(placed: &Placed) -> Result<(), String> {
    let text = files::read(&placed.file)?;
    let settled = settled(&text, &placed.row.id, &placed.row.quantity).ok_or_else(|| format!("{}: its state could not be found", placed.name()))?;
    println!("set to passing: {}", placed.name());
    fs::write(&placed.file, settled).map_err(|e| format!("{}: {e}", placed.file))
}

/// The file with one row's state set to passing and everything else left as it was written.
fn settled(text: &str, id: &str, quantity: &str) -> Option<String> {
    const HEAD: &str = "[[check]]";
    let mut parts: Vec<String> = text.split(HEAD).map(str::to_owned).collect();
    let is = |part: &str| {
        let rows = conformance_register::rows(&format!("{HEAD}{part}")).unwrap_or_default();
        rows.first().is_some_and(|r| r.id == id && r.quantity == quantity)
    };
    let part = parts.iter_mut().skip(1).find(|p| is(p))?;
    let key = |line: &str| line.split('=').next().unwrap_or_default().trim().to_owned();
    let lines = part.split_inclusive('\n').filter(|l| key(l) != "error");
    let mut done = false;
    let new: String = lines
        .map(|l| match key(l).as_str() {
            "state" => {
                done = true;
                l.replacen("target", "passing", 1).replacen("miss", "passing", 1)
            }
            _ => l.to_owned(),
        })
        .collect();
    *part = new;
    done.then(|| parts.join(HEAD))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settling_changes_one_row_and_keeps_the_rest() {
        let row = |quantity: &str, state: &str| {
            format!(
                "[[check]]\nid       = \"ABC-V1\" # why\nquantity = \"{quantity}\"\nat_most  = 1\nunit = \"\"\nsource = \"s\"\nvenue = \"component test\"\n{state}\n"
            )
        };
        let text = format!("# head\n{}\n{}", row("a", "state    = \"target\" # soon"), row("b", "state = \"miss\"\nerror = 2"));
        let wanted = format!("# head\n{}\n{}", row("a", "state    = \"passing\" # soon"), row("b", "state = \"miss\"\nerror = 2"));
        assert_eq!(settled(&text, "ABC-V1", "a").unwrap(), wanted);
        let both = settled(&wanted, "ABC-V1", "b").unwrap();
        assert!(both.ends_with("state = \"passing\"\n") && conformance_register::rows(&both).is_ok());
        assert_eq!(settled(&text, "ABC-V1", "c"), None);
    }
}
