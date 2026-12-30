//! Runs the acceptance tests in `conformance/` and judges what they report by the register.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::{fs, io, thread};

use conformance_register::{REPORTS, Row, State, Venue, Verdict, judge};
use serde::{Deserialize, Serialize};

use crate::register::rows::{self, Placed};
use crate::{deps, files, limits, report};

const OUT: &str = "out/conformance";
/// What each run found, for the merge job, which has several machines measure the same rows.
const RESULTS: &str = "out/conformance/results.json";
const LOST: &str = "nothing measures it any more. If its test needs graphics or the files of other machines, and this machine has none, it says so with conformance_register::not_here";
const MUTE: &str = "its test ended without a report, or never ran. A folder of tests needs a main.rs that names its files";

/// What this machine found about one row.
#[derive(Serialize, Deserialize)]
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
const FIRST_MISS: &str = "first miss";
const NOT_YET: &str = "not yet";
const NOT_HERE: &str = "not here";
const BROKEN: &str = "broken";

/// Which tests run. A package of tests says in its Cargo.toml that it is slow, so no single row can hide.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// What `verify` runs.
    Quick,
    /// What the merge job runs beside it.
    Slow(Part),
    All,
}

/// One of several machines that share the slow packages.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Part {
    /// From 1.
    number: usize,
    of: usize,
}

impl Part {
    /// `--slow` is all of them, and `--slow=2/3` the second of three.
    pub fn from(option: &str) -> Option<Part> {
        let part = match option.strip_prefix("--slow")? {
            "" => Part { number: 1, of: 1 },
            part => {
                let (number, of) = part.strip_prefix('=')?.split_once('/')?;
                Part { number: number.parse().ok()?, of: of.parse().ok()? }
            }
        };
        (1..=part.of).contains(&part.number).then_some(part)
    }

    /// Those that fall to this part. They are dealt out one by one in the order of their names, so every one falls to one part,
    /// also a new one that nobody thought of here.
    fn share(self, slow: BTreeSet<String>) -> BTreeSet<String> {
        slow.into_iter().skip(self.number - 1).step_by(self.of).collect()
    }
}

/// Runs the tests of the ids named, or all of that pace. `settle` also sets the states that were earned.
pub fn run(only: &[&str], pace: Pace, settle: bool) -> bool {
    conform(only, pace, settle).unwrap_or_else(|e| report(&[e]))
}

fn conform(only: &[&str], pace: Pace, settle: bool) -> Result<bool, String> {
    let all = rows::read()?;
    if let Some(id) = only.iter().find(|id| !all.iter().any(|p| p.row.id == **id)) {
        return Err(format!("{id} has no row in the register"));
    }
    let asked = |id: &str| only.is_empty() || only.contains(&id);
    let measured = measure(only, pace)?;
    let rows: Vec<&Placed> = all.iter().filter(|p| asked(&p.row.id) && (!matches!(pace, Pace::Slow(_)) || measured.runs(p))).collect();
    let (found, silent) = judged(&rows, &measured, !only.is_empty());
    let count = |word: &str| found.iter().filter(|f| f.verdict == word).count();
    let known = rows.iter().zip(&found).filter(|(p, f)| is_known_miss(p, f)).count();
    let mut broken = count(BROKEN);
    let named = measured.values.keys().chain(measured.excused.keys()).filter(|(id, _)| asked(id));
    for (id, quantity) in named.filter(|(id, quantity)| !all.iter().any(|p| (&p.row.id, &p.row.quantity) == (id, quantity))) {
        broken += 1;
        eprintln!("FAIL  {id}, {quantity}: a test names it, and it has no row in the register");
    }
    for target in unexplained(&rows, &found, &measured) {
        if only.is_empty() {
            broken += 1;
            eprintln!("FAIL  a test failed though every row of its package holds: cargo test {target}");
        } else {
            println!("note  a test failed that none of these rows explains: cargo test {target}");
        }
    }
    let (first, first_miss, elsewhere) = (count(FIRST), count(FIRST_MISS), count(NOT_HERE));
    let not_yet = count(NOT_YET) + first_miss - known;
    println!(
        "rows: {}, {broken} broken, {not_yet} not met yet, {known} missed as their documents say, {first} passed for the first time, {elsewhere} not measured here",
        rows.len()
    );
    if pace == Pace::Quick && !measured.left_out.is_empty() {
        let folders: BTreeSet<&str> = measured.left_out.iter().map(folder).collect();
        println!("slow, so left out here: {}. The merge job runs them too: cargo xtask conform --slow", Vec::from_iter(folders).join(", "));
    }
    if broken + silent > 0 || !only.is_empty() && not_yet > 0 {
        eprintln!("{}", measured.said);
    }
    if settle {
        set_states(&[found])?;
    } else {
        fs::create_dir_all(OUT).map_err(|e| format!("{OUT}: {e}"))?;
        fs::write(RESULTS, serde_json::to_string_pretty(&found).map_err(|e| e.to_string())?).map_err(|e| format!("{RESULTS}: {e}"))?;
        if first > 0 {
            println!("The merge job sets those that passed to passing");
        }
        if first_miss > 0 {
            println!("The merge job sets {first_miss} of those missed from target to miss");
        }
    }
    Ok(broken == 0)
}

/// Judges and prints each row, and counts the tests that ran and said nothing. `aloud` prints the targets without a test too.
fn judged(rows: &[&Placed], measured: &Measured, aloud: bool) -> (Vec<Found>, usize) {
    let mut found = Vec::new();
    let mut silent = 0;
    for placed in rows {
        let Row { id, quantity, .. } = &placed.row;
        let key = (id.clone(), quantity.clone());
        let values = measured.values.get(&key).map(Vec::as_slice).unwrap_or_default();
        let runs = measured.runs(placed);
        let (word, mut text) = if !runs && is_about(&measured.left_out, placed) {
            (NOT_HERE, "its test is slow".into())
        } else {
            told(placed, values, measured.excused.get(&key).map(String::as_str))
        };
        // A test that ran and said nothing has failed on its way.
        let mute = word == NOT_YET && values.is_empty() && runs;
        if mute {
            silent += 1;
            MUTE.clone_into(&mut text);
        }
        let is_silent = values.is_empty();
        let values = values.iter().map(|v| v.is_finite().then_some(*v)).collect();
        let one = Found { id: id.clone(), quantity: quantity.clone(), verdict: word.into(), values };
        if word == BROKEN {
            eprintln!("FAIL  {id}, {quantity}: {text}");
        } else if word != NOT_YET || aloud || !is_silent || mute {
            let shown = match word {
                HOLDS | FIRST => "pass",
                _ if is_known_miss(placed, &one) => "miss",
                _ => word,
            };
            println!("{shown}  {id}, {quantity}: {text}");
        }
        found.push(one);
    }
    (found, silent)
}

/// Whether a row is outside its limit, and no farther than its document says.
fn is_known_miss(placed: &Placed, found: &Found) -> bool {
    found.verdict == FIRST_MISS || placed.row.state == State::Miss && found.verdict == NOT_YET && !found.values.is_empty()
}

/// The failed tests of packages none of whose rows is missed. A test that misses its row may panic, so one that failed beside
/// such a row says nothing new. Any other is about something that has no row, and nobody would see it.
fn unexplained(rows: &[&Placed], found: &[Found], measured: &Measured) -> Vec<String> {
    let missed: Vec<&Placed> = rows.iter().zip(found).filter(|(_, f)| [NOT_YET, FIRST_MISS, BROKEN].contains(&f.verdict.as_str())).map(|(p, _)| *p).collect();
    let explains = |package: &str| measured.calls.iter().any(|c| package_of(c) == package && missed.iter().any(|p| c.is_about(&p.row)));
    measured.failed.iter().filter(|(package, _)| !explains(package)).map(|(package, target)| format!("--package {package} {target}")).collect()
}

/// The package and the target of each test program that failed, as Cargo names them at the end: `-p helio --test drive`.
fn failed(said: &str) -> BTreeSet<(String, String)> {
    let named = said.split('`').filter_map(|words| words.strip_prefix("-p ")?.split_once(' '));
    named.map(|(package, target)| (package.into(), target.into())).collect()
}

fn is_about(calls: &[limits::Call], placed: &Placed) -> bool {
    calls.iter().any(|c| c.is_about(&placed.row))
}

/// The folder in `conformance/` that a report stands in.
fn folder(call: &limits::Call) -> &str {
    call.file.split('/').nth(1).unwrap_or_default()
}

fn package_of(call: &limits::Call) -> String {
    format!("conformance-{}", folder(call))
}

fn told(placed: &Placed, values: &[f64], excuse: Option<&str>) -> (&'static str, String) {
    match verdict(placed, values, excuse) {
        // As far off as its document says. That blocks nothing, and it is no pass either.
        Verdict::Holds(text) if placed.row.state == State::Miss => (NOT_YET, text),
        Verdict::Holds(text) => (HOLDS, text),
        Verdict::FirstPass(text) => (FIRST, format!("{text}. For the first time")),
        Verdict::FirstMiss(text) => (FIRST_MISS, format!("{text}. For the first time")),
        Verdict::Broken(text) => (BROKEN, text),
        Verdict::NotYet(_) if values.is_empty() && !runs_here(&placed.row, excuse) => (NOT_HERE, excuse.unwrap_or("measured by a design script").into()),
        Verdict::NotYet(text) => (NOT_YET, text),
    }
}

/// Sets every row to passing that passed for the first time, and every target to miss that is as far off as its document says,
/// by what each machine found. One that any of them has seen fail stays as it is, or the next change would be refused for it.
/// And a check that is no target must still be measured somewhere.
pub fn settle(results: &[&str]) -> Vec<String> {
    let read = |path: &&str| serde_json::from_str(&files::read(path)?).map_err(|e| format!("{path}: {e}"));
    let settled = || {
        let machines: Vec<Vec<Found>> = results.iter().map(read).collect::<Result<_, String>>()?;
        let lost = lost(&machines)?;
        if lost.is_empty() { set_states(&machines).map(|()| lost) } else { Ok(lost) }
    };
    settled().unwrap_or_else(|e: String| vec![e])
}

/// The rows that no machine could measure, though they are no targets. GitHub has no machine with a graphics card, so a row
/// for one waits until there is another.
fn lost(machines: &[Vec<Found>]) -> Result<Vec<String>, String> {
    let is_held = |row: &Row| row.state != State::Target && !matches!(row.venue, Venue::DesignScript | Venue::GraphicsCard);
    let rows = rows::read()?;
    let lost = rows.iter().filter(|p| is_held(&p.row)).filter(|p| {
        let said: Vec<&str> = verdicts(machines, p).collect();
        !said.is_empty() && said.iter().all(|word| *word == NOT_HERE)
    });
    Ok(lost.map(|p| format!("{}: no machine measured it, and it is no target", p.name())).collect())
}

fn verdicts<'a>(machines: &'a [Vec<Found>], placed: &'a Placed) -> impl Iterator<Item = &'a str> {
    machines.iter().flatten().filter(|f| f.id == placed.row.id && f.quantity == placed.row.quantity).map(|f| f.verdict.as_str())
}

fn set_states(machines: &[Vec<Found>]) -> Result<(), String> {
    for placed in &rows::read()? {
        if let Some(state) = earned(&placed.row, |word| verdicts(machines, placed).any(|v| v == word)) {
            set(placed, state)?;
        }
    }
    Ok(())
}

/// The new state of a row, if the machines `said` what it takes. They may say anything, also of a row that can't have it.
fn earned(row: &Row, said: impl Fn(&str) -> bool) -> Option<State> {
    // What a design script measured, no test confirms.
    if row.venue == Venue::DesignScript || said(NOT_YET) || said(BROKEN) {
        return None;
    }
    match row.state {
        // Where one machine is within the limit and another isn't, only a miss holds on both.
        State::Target if said(FIRST_MISS) => row.error.map(|_| State::Miss),
        State::Target | State::Miss => said(FIRST).then_some(State::Passing),
        State::Passing => None,
    }
}

fn verdict(placed: &Placed, values: &[f64], excuse: Option<&str>) -> Verdict {
    let row = &placed.row;
    if row.venue == Venue::DesignScript && !values.is_empty() {
        return Verdict::Broken(limits::by_script(placed));
    }
    match judge(row, values, runs_here(row, excuse)) {
        Verdict::Broken(_) if values.is_empty() && row.limit().is_ok() && may_be_elsewhere(row.venue) => Verdict::Broken(LOST.into()),
        other => other,
    }
}

/// Whether a test on this machine can measure a row. Only one that needs more than this machine may say no.
fn runs_here(row: &Row, excuse: Option<&str>) -> bool {
    row.venue != Venue::DesignScript && !(may_be_elsewhere(row.venue) && excuse.is_some())
}

/// Whether it needs graphics, or what other machines found.
fn may_be_elsewhere(venue: Venue) -> bool {
    match venue {
        Venue::DesignScript | Venue::ComponentTest | Venue::HeadlessMission => false,
        Venue::SoftwareGraphics | Venue::GraphicsCard | Venue::SeveralMachines => true,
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
    /// The same for the tests of another pace, which didn't run.
    left_out: Vec<limits::Call>,
    /// What the tests printed.
    said: String,
    /// The package and the target of each test program that failed.
    failed: BTreeSet<(String, String)>,
}

impl Measured {
    /// Whether a test that ran is about a row. One that computes its quantity could be about every row of its id, so it
    /// is about none that a test of another pace names in full.
    fn runs(&self, placed: &Placed) -> bool {
        let key = (placed.row.id.clone(), placed.row.quantity.clone());
        let is_named = |calls: &[limits::Call]| calls.iter().any(|c| c.quantity.is_some() && c.is_about(&placed.row));
        let said = self.values.contains_key(&key) || self.excused.contains_key(&key);
        said || is_about(&self.calls, placed) && (is_named(&self.calls) || !is_named(&self.left_out))
    }
}

/// The packages with a test that reports, slow or not.
pub fn packages() -> Result<BTreeSet<String>, String> {
    Ok(limits::reports()?.calls.iter().map(package_of).collect())
}

/// Runs the test crates of that pace that report the wanted ids.
fn measure(only: &[&str], pace: Pace) -> Result<Measured, String> {
    let slow: BTreeSet<String> = deps::read()?.into_iter().filter(|c| c.slow).map(|c| c.name).collect();
    let part = if let Pace::Slow(part) = pace { part.share(slow.clone()) } else { BTreeSet::new() };
    let runs = |c: &limits::Call| match pace {
        Pace::Quick => !slow.contains(&package_of(c)),
        Pace::Slow(_) => part.contains(&package_of(c)),
        Pace::All => true,
    };
    let (calls, left_out): (Vec<limits::Call>, Vec<limits::Call>) = limits::reports()?.calls.into_iter().filter(|c| !c.excuse).partition(runs);
    let wanted = calls.iter().filter(|c| only.is_empty() || only.contains(&c.id.as_str()));
    let crates: BTreeSet<String> = wanted.map(package_of).collect();
    let mut found = Measured { calls, left_out, ..Measured::default() };
    if let Pace::Slow(Part { number, of }) = pace {
        let whose = if crates.is_empty() { "none".into() } else { Vec::from_iter(crates.iter().map(String::as_str)).join(", ") };
        println!("slow packages in part {number} of {of}: {whose}");
    }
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
    // A test that panics has often measured nothing, which `judge` sees. `unexplained` looks at the others.
    let mut tests = Command::new("cargo");
    tests.args(["test", "--locked", "--quiet", "--no-fail-fast"]).args(&packages).env(REPORTS, &reports);
    found.said = listen(tests.env("XTASK", std::env::current_exe().map_err(|e| e.to_string())?)).map_err(|e| format!("cargo: {e}"))?;
    found.failed = failed(&found.said);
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
/// would learn which test never ends, and so is a line of a test that starts with `note` and two spaces, which somebody should
/// read though nothing failed.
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
            } else if line.starts_with("note  ") {
                println!("{line}");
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

fn set(placed: &Placed, state: State) -> Result<(), String> {
    let text = files::read(&placed.file)?;
    let settled = settled(&text, &placed.row, state).ok_or_else(|| format!("{}: its state could not be found", placed.name()))?;
    println!("set to {}: {}", state.word(), placed.name());
    fs::write(&placed.file, settled).map_err(|e| format!("{}: {e}", placed.file))
}

/// The file with a new state for one row and everything else left as it was written.
fn settled(text: &str, row: &Row, state: State) -> Option<String> {
    #[derive(Deserialize)]
    struct File {
        check: Vec<Place>,
    }
    #[derive(Deserialize)]
    struct Place {
        id: String,
        quantity: String,
        state: toml::Spanned<String>,
        error: Option<toml::Spanned<f64>>,
    }
    let place = toml::from_str::<File>(text).ok()?.check.into_iter().find(|p| p.id == row.id && p.quantity == row.quantity)?;
    let quoted = format!("\"{}\"", state.word());
    let mut new = vec![(place.state.span(), quoted.as_str())];
    // A passing row has no error, so its whole line goes.
    if let Some(error) = place.error.filter(|_| state == State::Passing) {
        let start = text[..error.span().start].rfind('\n').map_or(0, |at| at + 1);
        let end = text[error.span().end..].find('\n').map_or(text.len(), |at| error.span().end + at + 1);
        new.push((start..end, ""));
    }
    new.sort_by_key(|(place, _)| std::cmp::Reverse(place.start));
    let mut text = text.to_owned();
    new.into_iter().for_each(|(place, words)| text.replace_range(place, words));
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of_a_component(id: &str, quantity: &str, state: &str) -> Row {
        let text = format!("[[check]]\nid='{id}'\nquantity='{quantity}'\nat_most=1\nunit=''\nsource='s'\nvenue='component test'\nstate={state}");
        conformance_register::rows(&text).unwrap().remove(0)
    }

    #[test]
    fn a_state_is_what_the_machines_saw_together() {
        let state = |state: &str, words: &[&str]| earned(&of_a_component("ABC-V1", "q", state), |word| words.contains(&word));
        let known = "'target'\nerror=2";
        assert_eq!([state(known, &[FIRST_MISS]), state(known, &[FIRST, FIRST_MISS]), state(known, &[FIRST_MISS, NOT_HERE])], [Some(State::Miss); 3]);
        assert_eq!([state(known, &[FIRST]), state("'target'", &[FIRST]), state("'miss'\nerror=2", &[FIRST, NOT_HERE])], [Some(State::Passing); 3]);
        assert_eq!([state(known, &[FIRST_MISS, NOT_YET]), state(known, &[FIRST_MISS, BROKEN]), state(known, &[NOT_HERE]), state(known, &[])], [None; 4]);
        // These words fit no such row. Somebody else's code may have written them.
        assert_eq!([state("'target'", &[FIRST_MISS]), state("'passing'", &[FIRST_MISS]), state("'miss'\nerror=2", &[FIRST_MISS])], [None; 3]);
    }

    #[test]
    fn settling_changes_one_row_and_keeps_the_rest() {
        let row = |quantity: &str, state: &str| {
            format!(
                "[[check]]\nid       = \"ABC-V1\" # why\nquantity = \"{quantity}\"\nat_most  = 1\nunit = \"\"\nsource = \"s\"\nvenue = \"component test\"\n{state}\n"
            )
        };
        let text = format!("# head\n{}\n{}", row("a", "state    = \"target\" # soon"), row("b", "state = \"miss\"\nerror = 2"));
        let wanted = format!("# head\n{}\n{}", row("a", "state    = \"passing\" # soon"), row("b", "state = \"miss\"\nerror = 2"));
        let settled = |text: &str, quantity: &str, state: State| settled(text, &of_a_component("ABC-V1", quantity, "'target'"), state);
        assert_eq!(settled(&text, "a", State::Passing).unwrap(), wanted);
        let known = text.replace("\"miss\"\n", "\"target\"\n");
        assert_eq!(settled(&known, "b", State::Miss).unwrap(), text);
        let both = settled(&wanted, "b", State::Passing).unwrap();
        assert!(both.ends_with("state = \"passing\"\n") && conformance_register::rows(&both).is_ok());
        assert_eq!(settled(&text, "c", State::Passing), None);
    }

    #[test]
    fn a_test_that_ends_early_is_no_other_machine() {
        let kind = |venue: &str, values: &[f64], excuse: Option<&str>| {
            let text = format!("[[check]]\nid='ABC-V1'\nquantity='q'\nat_most=1\nunit=''\nsource='s'\nvenue='{venue}'\nstate='passing'");
            match verdict(&Placed { file: "a.toml".into(), row: conformance_register::rows(&text).unwrap().remove(0) }, values, excuse) {
                Verdict::Holds(_) => "holds",
                Verdict::Broken(_) => "broken",
                Verdict::NotYet(_) => "not here",
                Verdict::FirstPass(_) | Verdict::FirstMiss(_) => "first",
            }
        };
        let why = Some("no graphics driver");
        assert_eq!([kind("graphics card", &[], None), kind("graphics card", &[], why), kind("graphics card", &[1.0], None)], ["broken", "not here", "holds"]);
        let alone = Some("no files of other machines");
        assert_eq!(
            [kind("several machines", &[], None), kind("several machines", &[], alone), kind("several machines", &[2.0], None)],
            ["broken", "not here", "broken"]
        );
        assert_eq!([kind("component test", &[], why), kind("design script", &[], None), kind("design script", &[1.0], None)], ["broken", "not here", "broken"]);
    }

    #[test]
    fn every_slow_package_falls_to_one_part() {
        for (count, of) in [(0, 3), (1, 3), (3, 3), (7, 3), (2, 1)] {
            let all: BTreeSet<String> = (0..count).map(|n| format!("conformance-{n}")).collect();
            let parts = (1..=of).map(|number| Part::from(&format!("--slow={number}/{of}")).unwrap().share(all.clone()));
            let mut dealt: Vec<String> = parts.flatten().collect();
            dealt.sort_unstable();
            assert_eq!(dealt, Vec::from_iter(all));
        }
        assert!(["--slow=0/3", "--slow=4/3", "--slow=1/0", "--slow=1", "--slow=", "--slowly", "--slow=-1/3"].iter().all(|part| Part::from(part).is_none()));
    }

    #[test]
    fn a_slow_test_hides_no_other() {
        let call = |id: &str| limits::Call { file: "conformance/a/tests/a.rs".into(), line: 1, id: id.into(), quantity: None, excuse: false };
        let row = |id: &str| {
            let text = format!("[[check]]\nid='{id}'\nquantity='q'\nat_most=1\nunit=''\nsource='s'\nvenue='component test'\nstate='passing'");
            Placed { file: "a.toml".into(), row: conformance_register::rows(&text).unwrap().remove(0) }
        };
        let named = |id: &str| limits::Call { quantity: Some("q".into()), ..call(id) };
        let measured = Measured {
            calls: vec![call("ABC-V2"), call("ABC-V3"), call("ABC-V5"), named("ABC-V6")],
            left_out: vec![call("ABC-V1"), call("ABC-V2"), named("ABC-V5"), call("ABC-V6")],
            ..Measured::default()
        };
        let words = |id: &str| judged(&[&row(id)], &measured, false).0.remove(0).verdict;
        // Slow, in both kinds of package, quick, and in none. Then in both, and named in full by the slow or the quick one.
        assert_eq!(["ABC-V1", "ABC-V2", "ABC-V3", "ABC-V4"].map(words), [NOT_HERE, BROKEN, BROKEN, BROKEN]);
        assert_eq!(["ABC-V5", "ABC-V6"].map(words), [NOT_HERE, BROKEN]);
    }

    #[test]
    fn a_failed_test_without_a_row_is_named() {
        let said = "error: 2 targets failed:\n    `-p conformance-a --test a`\n    `-p conformance-b --lib`\nerror: test failed, to rerun pass `-p conformance-a --test a`";
        let call = |file: &str, id: &str| limits::Call { file: file.into(), line: 1, id: id.into(), quantity: None, excuse: false };
        let measured = Measured {
            calls: vec![call("conformance/a/tests/a.rs", "ABC-V1"), call("conformance/b/tests/b.rs", "ABC-V2")],
            failed: failed(said),
            ..Measured::default()
        };
        let row = |id: &str| {
            let text = format!("[[check]]\nid='{id}'\nquantity='q'\nat_most=1\nunit=''\nsource='s'\nvenue='component test'\nstate='target'");
            Placed { file: "a.toml".into(), row: conformance_register::rows(&text).unwrap().remove(0) }
        };
        let (one, two) = (row("ABC-V1"), row("ABC-V2"));
        let found = |id: &str, verdict: &str| Found { id: id.into(), quantity: "q".into(), verdict: verdict.into(), values: Vec::new() };
        let named = |a: &str, b: &str| unexplained(&[&one, &two], &[found("ABC-V1", a), found("ABC-V2", b)], &measured);
        assert_eq!(named(HOLDS, FIRST), ["--package conformance-a --test a", "--package conformance-b --lib"]);
        assert_eq!(named(NOT_YET, NOT_HERE), ["--package conformance-b --lib"]);
        assert_eq!(named(BROKEN, NOT_YET), [""; 0]);
    }
}
