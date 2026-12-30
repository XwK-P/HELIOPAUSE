//! Flies our flights on this machine, and compares the sheets of several.

use std::path::Path;
use std::process::ExitCode;

use conformance_same_bits::sheet::{Sheet, shown};
use conformance_same_bits::{answers, compare, machine, maths, recorded};

const HELP: &str = "\
same-bits fly FILE               fly every flight on this machine and write the answers to a sheet
same-bits compare FOLDER [FILE]  name what differs between the machines whose sheets are in FOLDER, as
                                 same-bits-linux/same-bits.txt and so on, or between other sheets there
same-bits compare-all FOLDER     the same, with every answer that differs
same-bits record FOLDER          write what all of them agree on to baselines/flights.toml
same-bits settle FOLDER COPY [--alters-results] [--new-flights] MACHINE ...
                                 for the merge job: whether a change may go in that these machines have flown, by what
                                 is recorded here. COPY has the files of the change, and what is new is written there
same-bits values FUNCTION BLOCK  the inputs and results of a block of a function of helio-math, such as sin 37

Build it with --release, or the answers are those of a debug build.";

const SHEET: &str = "same-bits.txt";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["fly", file] => fly(Path::new(file)),
        ["compare", folder] => told(Path::new(folder), SHEET, false),
        ["compare", folder, file] => told(Path::new(folder), file, false),
        ["compare-all", folder] => told(Path::new(folder), SHEET, true),
        ["record", folder] => record(Path::new(folder)),
        ["settle", folder, copy, ref rest @ ..] => settle(Path::new(folder), Path::new(copy), rest),
        ["values", function, block] => values(function, block),
        _ => Err(HELP.into()),
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn fly(file: &Path) -> Result<bool, String> {
    let mut about = machine::about();
    let untried = maths::untried()?;
    if !untried.is_empty() {
        about.insert("functions of helio-math that nobody tries yet".into(), untried.join(", "));
    }
    let sheet = Sheet { about, answers: answers()? };
    std::fs::write(file, sheet.text()?).map_err(|e| format!("{}: {e}", file.display()))?;
    println!("{} answers of {} in {}", sheet.answers.len(), sheet.about["machine"], file.display());
    Ok(true)
}

/// Whether there are at least two good sheets, and all say the same.
fn told(folder: &Path, file: &str, everything: bool) -> Result<bool, String> {
    let (machines, wrong) = compare::read(folder, file)?;
    let differences = compare::differences(&machines);
    for machine in &machines {
        let about: Vec<String> = machine.sheet.about.iter().map(|(key, value)| format!("{} {}", shown(key), shown(value))).collect();
        println!("{}: {}", machine.name, about.join("; "));
    }
    compare::told(&machines, &differences, everything).iter().chain(&wrong).for_each(|line| println!("{line}"));
    let ours = differences.iter().filter(|one| one.is_ours()).count();
    let asked = compare::asked(&machines);
    println!("{ours} of {asked} answers differ between {} machines", machines.len());
    if let (SHEET, Some(machine)) = (file, machines.first()) {
        recorded::told(&recorded::read()?, &machine.sheet).iter().for_each(|line| println!("{line}"));
    }
    Ok(ours == 0 && wrong.is_empty() && machines.len() > 1 && asked > 0) // not a limit: whether there is anything to compare
}

fn record(folder: &Path) -> Result<bool, String> {
    if !told(folder, SHEET, false)? {
        return Err("Nothing was recorded, because the machines don't agree.".into());
    }
    let (machines, _) = compare::read(folder, SHEET)?;
    let lacking = compare::lacking(&machines, &compare::ALL, None);
    if !lacking.is_empty() {
        return Err(format!("Nothing was recorded: {}.", lacking.join(", and ")));
    }
    std::fs::write(machine::repository().join(recorded::FILE), recorded::text(&machines)?).map_err(|e| format!("{}: {e}", recorded::FILE))?;
    println!("wrote {}", recorded::FILE);
    Ok(true)
}

/// Whether the change may go in. The first line says why.
fn settle(folder: &Path, copy: &Path, rest: &[&str]) -> Result<bool, String> {
    let (says, expected): (Vec<&str>, Vec<&str>) = rest.iter().partition(|word| word.starts_with("--"));
    if let Some(unknown) = says.iter().find(|word| !["--alters-results", "--new-flights"].contains(word)) {
        return Err(format!("{unknown} is none of the words that settle knows."));
    }
    let says = recorded::Says { alters: says.contains(&"--alters-results"), asks: says.contains(&"--new-flights") };
    let (machines, wrong) = compare::read(folder, SHEET)?;
    let lacking = compare::lacking(&machines, &expected, None);
    let differ = compare::differences(&machines).iter().filter(|one| one.is_ours()).count();
    // not a limit: whether these sheets say one thing
    if expected.is_empty() || differ > 0 || !wrong.is_empty() || !lacking.is_empty() {
        return Err(format!("Nothing can be recorded: {differ} answers differ. {}", [wrong, lacking].concat().join(", and ")));
    }
    let settled = recorded::settle(&recorded::read()?, &recorded::read_in(copy)?, &machines, says)?;
    settled.lines.iter().for_each(|line| println!("{line}"));
    if let Some(text) = settled.text {
        std::fs::write(copy.join(recorded::FILE), text).map_err(|e| format!("{}: {e}", recorded::FILE))?;
    }
    Ok(settled.may)
}

fn values(name: &str, block: &str) -> Result<bool, String> {
    let function = maths::OURS.iter().find(|function| function.name == name).ok_or("helio-math has no such function.")?;
    let block = block.parse().map_err(|_| "A block is a whole number.")?;
    maths::values(function, block).iter().for_each(|line| println!("{line}"));
    Ok(true)
}
