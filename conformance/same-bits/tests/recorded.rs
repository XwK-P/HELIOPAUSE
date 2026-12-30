//! TST-04: a change that alters a recorded result and doesn't say so is refused. The program is started here as the merge job
//! starts it: `same-bits settle`, with the sheets of Linux and ARM and a copy of the repository. This test flies nothing.

use std::path::{Path, PathBuf};
use std::process::Command;

use conformance_register::report;
use conformance_same_bits::recorded::FILE;
use conformance_same_bits::sheet::{Answer, Sheet};

type Answers = Vec<Answer>;
type Change = fn(&mut Answers);

const MACHINES: [&str; 2] = ["linux", "arm"];
/// What the merge job says of a change: that its pull request has the label "alters results", and that it touches
/// `conformance/same-bits`, where the flights are.
const LABEL: &str = "--alters-results";
const TOUCHES: &str = "--new-flights";
const EVERY: [&[&str]; 4] = [&[], &[LABEL], &[TOUCHES], &[LABEL, TOUCHES]];

/// What is recorded before each case: two flights with a file of their own, a firing without one, and a function. The last is
/// none of ours, and nobody records it.
fn flown() -> Answers {
    let flight = |name: &str, height: u64| {
        let moments = (1..4).map(|n| Answer::new(name, &format!("second {n}"), "height", format!("{:016x}", height * n)));
        let first = Answer::new(name, "the file", "content", format!("{:016x}", height + 1));
        [vec![first], moments.collect(), vec![Answer::new(name, "the end", "hash", hash(height))]].concat()
    };
    let firing = [Answer::new("a firing", "second 1", "thrust", "12".into()), Answer::new("a firing", "the end", "hash", hash(3000))];
    let functions = ["helio-math sin", "the system's own sin"].map(|name| Answer::new(name, "block 0", "inputs", "56".into()));
    [flight("low orbit", 1000), flight("into the moon", 2000), firing.into(), functions.into()].concat()
}

/// As `helio drive` answers.
fn hash(number: u64) -> String {
    format!(r#"{{"hash":"{number:016x}"}}"#)
}

fn answer<'a>(answers: &'a mut Answers, flight: &str, moment: &str) -> &'a mut String {
    &mut answers.iter_mut().find(|answer| answer.to.flight == flight && answer.to.moment == moment).expect("it is asked for in flown()").is
}

/// Another last digit, so that a hash stays a hash.
fn alter(is: &mut String) {
    let last = is.rfind(|c: char| c.is_ascii_hexdigit()).expect("every answer here has a digit");
    let digit = if is[last..].starts_with('0') { "1" } else { "0" };
    is.replace_range(last..=last, digit);
}

fn add_flight(answers: &mut Answers, name: &str) {
    answers.push(Answer::new(name, "the file", "content", format!("{:016x}", 78)));
    answers.push(Answer::new(name, "the end", "hash", hash(90)));
}

fn fly_low_orbit_otherwise(answers: &mut Answers) {
    alter(answer(answers, "low orbit", "the file"));
    alter(answer(answers, "low orbit", "the end"));
}

/// A change, and the flight that has to be named.
type Case = (&'static str, &'static str, Change);

/// What alters a recorded result: another hash, other answers, or a flight that isn't flown any more.
const ALTERED: [Case; 9] = [
    ("the last hash of a flight", "low orbit", |all| alter(answer(all, "low orbit", "the end"))),
    ("an answer in the middle of a flight, and not its hash", "into the moon", |all| alter(answer(all, "into the moon", "second 2"))),
    ("the last hash of a firing", "a firing", |all| alter(answer(all, "a firing", "the end"))),
    ("the results of a function", "helio-math sin", |all| alter(answer(all, "helio-math sin", "block 0"))),
    ("an answer that is gone", "low orbit", |all| all.retain(|one| !(one.to.flight == "low orbit" && one.to.moment == "second 3"))),
    ("an answer more", "a firing", |all| all.insert(11, Answer::new("a firing", "second 2", "thrust", "12".into()))),
    ("the hash is gone", "a firing", |all| all.retain(|one| !(one.to.flight == "a firing" && one.to.moment == "the end"))),
    ("a flight that isn't flown any more", "into the moon", |all| all.retain(|one| one.to.flight != "into the moon")),
    ("a function that isn't tried any more", "helio-math sin", |all| all.retain(|one| one.to.flight != "helio-math sin")),
];

/// What alters one and brings a flight that nobody had recorded.
const BOTH: [Case; 3] = [
    ("a flight under another name", "into the moon", |all| {
        all.iter_mut().filter(|one| one.to.flight == "into the moon").for_each(|one| one.to.flight = "onto the moon".into());
    }),
    ("a flight beside a new one", "into the moon", |all| {
        alter(answer(all, "into the moon", "the end"));
        add_flight(all, "past jupiter");
    }),
    ("a flight beside one that flies something else now", "into the moon", |all| {
        alter(answer(all, "into the moon", "the end"));
        fly_low_orbit_otherwise(all);
    }),
];

/// What alters none and brings a flight. That can come only with a change to `conformance/same-bits`.
const NEW: [Case; 4] = [
    ("a new flight", "past jupiter", |all| add_flight(all, "past jupiter")),
    // So many signs, and these, are allowed (conformance/same-bits/README.md, on adding a flight).
    ("a new flight with a long name", "Past Jupiter 2", |all| add_flight(all, &format!("{:x<80}", "Past Jupiter 2, by day: fast_and-far "))),
    ("a flight that flies something else now", "low orbit", fly_low_orbit_otherwise),
    ("a new flight beside one that flies something else now", "past jupiter", |all| {
        fly_low_orbit_otherwise(all);
        add_flight(all, "past jupiter");
    }),
];

const UNCHANGED: [Case; 2] = [("nothing", "", |_| ()), ("a function of the system", "", |all| alter(answer(all, "the system's own sin", "block 0")))];

/// What no word lets in: the merge job writes nothing but hashes into the file (docs/tech/07, section 7), and a name that is
/// recorded has a largest length and few signs (conformance/same-bits/README.md, on adding a flight).
const UNFIT: [Case; 4] = [
    ("a sentence for a hash", "past jupiter", |all| {
        add_flight(all, "past jupiter");
        *answer(all, "past jupiter", "the end") = r#"{"hash":"not worked out yet"}"#.into();
    }),
    ("a sentence for the fingerprint of what is flown", "past jupiter", |all| {
        add_flight(all, "past jupiter");
        *answer(all, "past jupiter", "the file") = "the same as before".into();
    }),
    ("a name that is too long", "Past Jupiter 2", |all| add_flight(all, &format!("{:x<81}", "Past Jupiter 2 "))),
    ("a name with a sign that ends a text", "past jupiter", |all| add_flight(all, r#"past jupiter" = {} #"#)),
];

/// Its answers are others than the recorded ones, though all that were recorded are still there, side by side.
const APART: Case = ("an answer more, apart from the others of its flight", "low orbit", |all| {
    all.push(Answer::new("low orbit", "second 9", "height", "12".into()));
});

#[test]
fn an_altered_result_needs_its_label() {
    let unlabeled = ALTERED.iter().chain(&BOTH).chain([&APART]).flat_map(|case| [EVERY[0], EVERY[2]].map(|words| (case, words)));
    let from_elsewhere = BOTH.iter().chain(&NEW).flat_map(|case| [EVERY[0], EVERY[1]].map(|words| (case, words)));
    let unfit = UNFIT.iter().flat_map(|case| EVERY.map(|words| (case, words)));
    let refused =
        unlabeled.chain(from_elsewhere).chain(unfit).map(|((case, flight, change), words)| (*case, is_refused(case, flight, changed(*change), words)));
    report("TST-04", "unlabeled changes of a recorded result that aren't refused, or whose flight isn't named", count(refused));
    let labeled = ALTERED.iter().flat_map(|case| [EVERY[1], EVERY[3]].map(|words| (case, words))).chain(BOTH.iter().map(|case| (case, EVERY[3])));
    let new = NEW.iter().flat_map(|case| [EVERY[2], EVERY[3]].map(|words| (case, words)));
    let recorded = labeled.chain(new).map(|(case, words)| (case, words, true));
    let kept = UNCHANGED.iter().flat_map(|case| EVERY.map(|words| (case, words, false)));
    let others = recorded.chain(kept).map(|((case, _, change), words, is_new)| (*case, goes_in(case, words, changed(*change), is_new)));
    report("TST-04", "labeled changes, and changes that alter no result, that are refused or not recorded", count(others));
}

/// The label says that a result is meant to be another one. It doesn't say which, so without good sheets nothing goes in.
#[test]
fn nothing_is_recorded_that_the_machines_do_not_agree_on() {
    let [linux, arm] = MACHINES;
    let moved = || changed(|all| alter(answer(all, "low orbit", "the end")));
    let cases: [(&str, Vec<Handed>); 5] = [
        ("a result that only one machine alters", vec![sheet(linux, COMMIT, moved()), sheet(arm, COMMIT, flown())]),
        ("no sheet of ARM", vec![sheet(linux, COMMIT, moved())]),
        ("no sheet at all", vec![]),
        ("a sheet of another commit", vec![sheet(linux, COMMIT, moved()), sheet(arm, &"2".repeat(40), moved())]),
        ("a sheet that was cut off", {
            let mut sheets = agreed(&moved());
            sheets[1].1.truncate(100);
            sheets
        }),
    ];
    let cases = cases.iter().flat_map(|(case, sheets)| [EVERY[0], EVERY[3]].map(|words| (*case, is_unjudged(case, sheets, words))));
    report("TST-04", "results that are recorded though the machines don't agree on them", count(cases));
}

/// Says what went wrong, and counts it.
fn count<'a>(cases: impl Iterator<Item = (&'a str, Result<(), String>)>) -> f64 {
    let wrong = cases.filter_map(|(case, is)| is.err().map(|why| println!("{case}: {why}")));
    wrong.count() as f64
}

fn changed(change: Change) -> Answers {
    let mut answers = flown();
    change(&mut answers);
    answers
}

fn is_refused(case: &str, flight: &str, answers: Answers, words: &[&str]) -> Result<(), String> {
    let copy = Copy::new(case)?;
    let before = copy.recorded()?;
    let (code, said) = copy.settle(&agreed(&answers), words)?;
    let is_unchanged = copy.recorded()? == before;
    if code == Some(1) && said.contains(flight) && is_unchanged {
        Ok(())
    } else {
        Err(format!("exit code {code:?} with {words:?}, and the file is as before: {is_unchanged}. {said}"))
    }
}

fn is_unjudged(case: &str, sheets: &[Handed], words: &[&str]) -> Result<(), String> {
    let copy = Copy::new(case)?;
    let before = copy.recorded()?;
    let (code, said) = copy.settle(sheets, words)?;
    if code.is_some_and(|code| code != 0) && copy.recorded()? == before { Ok(()) } else { Err(format!("exit code {code:?} with {words:?}. {said}")) }
}

/// It goes in, and from then on its own results are the recorded ones.
fn goes_in(case: &str, words: &[&str], answers: Answers, is_new: bool) -> Result<(), String> {
    let copy = Copy::new(case)?;
    let before = copy.recorded()?;
    let (code, said) = copy.settle(&agreed(&answers), words)?;
    let after = copy.recorded()?;
    if code != Some(0) || (after != before) != is_new {
        return Err(format!("exit code {code:?} with {words:?}, and the file is another one: {}. {said}", after != before));
    }
    let (code, said) = copy.settle(&agreed(&answers), &[])?;
    if code != Some(0) || copy.recorded()? != after {
        return Err(format!("the same again: exit code {code:?}. {said}"));
    }
    // Each of its flights is held against what was recorded just now.
    for last in
        answers.chunk_by(|a, b| a.to.flight == b.to.flight).map(|flight| &flight[flight.len() - 1]).filter(|last| last.to.flight != "the system's own sin")
    {
        let mut other = answers.clone();
        other.iter_mut().filter(|one| one.to == last.to).for_each(|one| alter(&mut one.is));
        let (code, said) = copy.settle(&agreed(&other), &[])?;
        if code != Some(1) || copy.recorded()? != after {
            return Err(format!("{} isn't recorded: exit code {code:?}. {said}", last.to.flight));
        }
    }
    Ok(())
}

/// A commit that these sheets are of.
const COMMIT: &str = "1111111111111111111111111111111111111111";

/// A machine, and the text of its sheet.
type Handed = (&'static str, String);

fn sheet(machine: &'static str, commit: &str, answers: Answers) -> Handed {
    let about = [("machine", machine), ("commit", commit)].map(|(key, value)| (key.to_string(), value.to_string()));
    (machine, Sheet { about: about.into(), answers }.text().expect("what we write we can read"))
}

/// Both machines say the same.
fn agreed(answers: &Answers) -> Vec<Handed> {
    MACHINES.map(|machine| sheet(machine, COMMIT, answers.clone())).into()
}

/// A repository with nothing in it but recorded results, and beside it the sheets that the machines hand over.
struct Copy(PathBuf);

impl Copy {
    /// The first results are recorded by the program itself.
    fn new(case: &str) -> Result<Copy, String> {
        let copy = Copy(Path::new(env!("CARGO_TARGET_TMPDIR")).join("recorded").join(case));
        drop(std::fs::remove_dir_all(&copy.0));
        std::fs::create_dir_all(copy.0.join("baselines")).map_err(|e| e.to_string())?;
        match copy.settle(&agreed(&flown()), &[TOUCHES])? {
            (Some(0), _) => Ok(copy),
            (code, said) => Err(format!("the first results aren't recorded: exit code {code:?}. {said}")),
        }
    }

    fn recorded(&self) -> Result<String, String> {
        std::fs::read_to_string(self.0.join(FILE)).map_err(|e| format!("{FILE}: {e}"))
    }

    /// Its exit code, and what it says.
    fn settle(&self, sheets: &[Handed], words: &[&str]) -> Result<(Option<i32>, String), String> {
        let folder = self.0.join("sheets");
        drop(std::fs::remove_dir_all(&folder));
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        for (machine, text) in sheets {
            let own = folder.join(format!("same-bits-{machine}"));
            std::fs::create_dir(&own).and_then(|()| std::fs::write(own.join("same-bits.txt"), text)).map_err(|e| e.to_string())?;
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_same-bits"));
        command.arg("settle").arg(&folder).arg(&self.0).args(words).args(MACHINES);
        let out = command.output().map_err(|e| e.to_string())?;
        Ok((out.status.code(), [out.stdout, out.stderr].map(|text| String::from_utf8_lossy(&text).into_owned()).concat()))
    }
}
