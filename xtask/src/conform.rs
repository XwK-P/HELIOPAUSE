//! Runs the acceptance tests in `conformance/` and judges what they report by the register.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::{fs, io, thread};

use conformance_register::{REPORTS, Row, State, Venue, Verdict, judge};
use serde::{Deserialize, Serialize};

use crate::register::rows::{self, Placed};
use crate::{files, limits};

const OUT: &str = "out/conformance";
/// What each run found, for the merge job, which has several machines measure the same rows.
const RESULTS: &str = "out/conformance/results.json";
const LOST: &str = "nothing measures it any more. If its test needs graphics that this machine doesn't have, it says so with conformance_register::not_here";
const MUTE: &str = "its test ended without a report, or never ran. A folder of tests needs a main.rs that names its files";

/// What this machine found about one row.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Found {
    id: String,
    quantity: String,
    /// One of the words below.
    verdict: String,
    /// One that isn't a number is null.
    values: Vec<Option<f64>>,
}

const HOLDS: &str = "holds";
const FIRST: &str = "first pass";
const NOT_YET: &str = "not yet";
const NOT_HERE: &str = "not here";
const BROKEN: &str = "broken";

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
    let Measured { values, excused, calls, said } = measure(only)?;
    let mut found = Vec::new();
    let mut silent = 0;
    for placed in &rows {
        let Row { id, quantity, .. } = &placed.row;
        let key = (id.clone(), quantity.clone());
        let of_row = values.get(&key).map(Vec::as_slice).unwrap_or_default();
        let (word, mut text) = told(placed, of_row, excused.get(&key).map(String::as_str));
        // A test that ran and said nothing has failed on its way.
        let mute = word == NOT_YET && of_row.is_empty() && calls.iter().any(|c| c.is_about(&placed.row));
        if mute {
            silent += 1;
            MUTE.clone_into(&mut text);
        }
        let print = match word {
            HOLDS | FIRST => "pass",
            BROKEN => "FAIL",
            other => other,
        };
        if word != NOT_YET || !only.is_empty() || !of_row.is_empty() || mute {
            println!("{print}  {id}, {quantity}: {text}");
        }
        let values = of_row.iter().map(|v| v.is_finite().then_some(*v)).collect();
        found.push(Found { id: id.clone(), quantity: quantity.clone(), verdict: word.into(), values });
    }
    let count = |word: &str| found.iter().filter(|f| f.verdict == word).count();
    let mut broken = count(BROKEN);
    let unknown = values
        .keys()
        .chain(excused.keys())
        .filter(|(id, quantity)| (only.is_empty() || only.contains(&id.as_str())) && !rows.iter().any(|p| (&p.row.id, &p.row.quantity) == (id, quantity)));
    for (id, quantity) in unknown {
        broken += 1;
        println!("FAIL  {id}, {quantity}: a test names it, and it has no row in the register");
    }
    let (first, not_yet, elsewhere) = (count(FIRST), count(NOT_YET), count(NOT_HERE));
    println!("rows: {}, {broken} broken, {not_yet} targets not met yet, {first} passed for the first time, {elsewhere} not measured here", rows.len());
    if broken + silent > 0 || !only.is_empty() && not_yet > 0 {
        eprintln!("{said}");
    }
    if settle {
        set_first_passes(&[found])?;
    } else {
        fs::create_dir_all(OUT).map_err(|e| format!("{OUT}: {e}"))?;
        fs::write(RESULTS, serde_json::to_string_pretty(&found).map_err(|e| e.to_string())?).map_err(|e| format!("{RESULTS}: {e}"))?;
        if first > 0 {
            println!("The merge job sets them to passing. Until it runs, in a change of its own: cargo xtask conform --settle");
        }
    }
    Ok(broken == 0)
}

fn told(placed: &Placed, values: &[f64], excuse: Option<&str>) -> (&'static str, String) {
    match verdict(placed, values, excuse) {
        Verdict::Holds(text) => (HOLDS, text),
        Verdict::FirstPass(text) => (FIRST, format!("{text}. For the first time")),
        Verdict::Broken(text) => (BROKEN, text),
        Verdict::NotYet(_) if values.is_empty() && !runs_here(&placed.row, excuse) => (NOT_HERE, excuse.unwrap_or("measured by a design script").into()),
        Verdict::NotYet(text) => (NOT_YET, text),
    }
}

/// Sets every row to passing that passed for the first time, by what each machine found. One that any of them has seen fail
/// stays as it is, or the next change would be refused for it.
pub fn settle(results: &[&str]) -> Result<(), String> {
    let read = |path: &&str| serde_json::from_str(&files::read(path)?).map_err(|e| format!("{path}: {e}"));
    let machines: Vec<Vec<Found>> = results.iter().map(read).collect::<Result<_, String>>()?;
    set_first_passes(&machines)
}

fn set_first_passes(machines: &[Vec<Found>]) -> Result<(), String> {
    for placed in &rows::read()? {
        let said = |word: &str| machines.iter().flatten().any(|f| f.id == placed.row.id && f.quantity == placed.row.quantity && f.verdict == word);
        if said(FIRST) && !said(NOT_YET) && !said(BROKEN) && matches!(placed.row.state, State::Target | State::Miss) {
            set_passing(placed)?;
        }
    }
    Ok(())
}

fn verdict(placed: &Placed, values: &[f64], excuse: Option<&str>) -> Verdict {
    let row = &placed.row;
    if row.venue == Venue::DesignScript && !values.is_empty() {
        return Verdict::Broken(limits::by_script(placed));
    }
    match judge(row, values, runs_here(row, excuse)) {
        Verdict::Broken(_) if values.is_empty() && row.limit().is_ok() && matches!(row.venue, Venue::SoftwareGraphics | Venue::GraphicsCard) => {
            Verdict::Broken(LOST.into())
        }
        other => other,
    }
}

/// Whether a test on this machine can measure a row. Only one that needs graphics may say no.
fn runs_here(row: &Row, excuse: Option<&str>) -> bool {
    match row.venue {
        Venue::DesignScript => false,
        Venue::ComponentTest | Venue::HeadlessMission => true,
        Venue::SoftwareGraphics | Venue::GraphicsCard => excuse.is_none(),
    }
}

#[derive(Default)]
struct Measured {
    /// By id and quantity.
    values: BTreeMap<(String, String), Vec<f64>>,
    /// Why this machine can't measure a quantity, as its test says.
    excused: BTreeMap<(String, String), String>,
    /// What the tests report, or would if they came that far.
    calls: Vec<limits::Call>,
    /// What the tests printed.
    said: String,
}

/// Runs the test crates that report the wanted ids.
fn measure(only: &[&str]) -> Result<Measured, String> {
    let calls: Vec<limits::Call> = limits::reports()?.calls.into_iter().filter(|c| !c.excuse).collect();
    let wanted = calls.iter().filter(|c| only.is_empty() || only.contains(&c.id.as_str()));
    let crates: BTreeSet<String> = wanted.filter_map(|c| c.file.split('/').nth(1)).map(|folder| format!("conformance-{folder}")).collect();
    let mut found = Measured { calls, ..Measured::default() };
    if crates.is_empty() {
        return Ok(found);
    }
    fs::create_dir_all(OUT).map_err(|e| format!("{OUT}: {e}"))?;
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    // Another run in this folder has a file of its own.
    let reports = here.join(OUT).join(format!("reports-{}.jsonl", std::process::id()));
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
    found.said = listen(tests.env("XTASK", std::env::current_exe().map_err(|e| e.to_string())?)).map_err(|e| format!("cargo: {e}"))?;
    let told = files::read(&reports.to_string_lossy())?;
    fs::remove_file(&reports).map_err(|e| format!("{}: {e}", reports.display()))?;
    for r in conformance_register::read_reports(&told)? {
        match r.not_here {
            Some(why) => drop(found.excused.insert((r.id, r.quantity), why)),
            None => found.values.entry((r.id, r.quantity)).or_default().push(r.value.unwrap_or(f64::NAN)),
        }
    }
    Ok(found)
}

/// Runs the tests and gives back all they said. What Cargo says about one that takes long is passed on at once, or nobody
/// would learn which test never ends.
fn listen(tests: &mut Command) -> io::Result<String> {
    let mut child = tests.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let errors = child.stderr.take().map(|mut pipe| {
        thread::spawn(move || {
            let mut all = Vec::new();
            pipe.read_to_end(&mut all).map(|_| all)
        })
    });
    let mut said = String::new();
    if let Some(pipe) = child.stdout.take() {
        for line in BufReader::new(pipe).split(b'\n') {
            let line = String::from_utf8_lossy(&line?).into_owned();
            if line.contains("has been running for over") {
                eprintln!("{line}");
            }
            said.push_str(&line);
            said.push('\n');
        }
    }
    child.wait()?;
    if let Some(Ok(all)) = errors.map(thread::JoinHandle::join) {
        said.push_str(&String::from_utf8_lossy(&all?));
    }
    Ok(said)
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

    #[test]
    fn a_test_that_ends_early_is_no_other_machine() {
        let kind = |venue: &str, values: &[f64], excuse: Option<&str>| {
            let text = format!("[[check]]\nid='ABC-V1'\nquantity='q'\nat_most=1\nunit=''\nsource='s'\nvenue='{venue}'\nstate='passing'");
            match verdict(&Placed { file: "a.toml".into(), row: conformance_register::rows(&text).unwrap().remove(0) }, values, excuse) {
                Verdict::Holds(_) => "holds",
                Verdict::Broken(_) => "broken",
                Verdict::NotYet(_) => "not here",
                Verdict::FirstPass(_) => "first",
            }
        };
        let why = Some("no graphics driver");
        assert_eq!([kind("graphics card", &[], None), kind("graphics card", &[], why), kind("graphics card", &[1.0], None)], ["broken", "not here", "holds"]);
        assert_eq!([kind("component test", &[], why), kind("design script", &[], None), kind("design script", &[1.0], None)], ["broken", "not here", "broken"]);
    }
}
