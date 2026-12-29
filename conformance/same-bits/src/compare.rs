//! Reads the sheets of several machines and names every answer that isn't the same on all of them.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use crate::sheet::{Question, Sheet, shown};

/// The folder of a machine is called this and its name.
const FOLDER: &str = "same-bits-";
/// Flights whose name begins like this show how far the machines' own libraries are apart. No flight of ours depends on them.
pub const NOT_OURS: &str = "the system's own ";
/// The machines that every player's computer is like. What they agree on may be recorded.
pub const ALL: [&str; 4] = ["linux", "arm", "mac", "windows"];
/// So many answers of the first moment are written out, and so much of each, unless all are asked for.
const SHOWN: usize = 12;
const LONG: usize = 160;

pub struct Machine {
    /// That of its folder, as it can be shown.
    pub name: String,
    pub sheet: Sheet,
}

impl Machine {
    /// The folder says whose sheet it is, and the sheet has to agree: `linux` may be called `linux-debug`, but not `mac`.
    pub fn of(folder: &str, sheet: Sheet) -> Result<Machine, String> {
        let name = shown(folder);
        match sheet.about.get("machine") {
            Some(own) if !own.is_empty() && name.starts_with(own.as_str()) => Ok(Machine { name, sheet }),
            Some(own) => Err(format!("it says that it is of {}", shown(own))),
            None => Err("it doesn't say whose it is".into()),
        }
    }

    /// What it says itself: two folders may hold sheets of one machine.
    pub fn own(&self) -> &str {
        self.sheet.about.get("machine").map_or("", String::as_str)
    }
}

pub struct Difference<'a> {
    pub to: &'a Question,
    /// Each machine and what it said, if it said anything.
    pub said: Vec<(&'a str, Option<&'a str>)>,
}

impl Difference<'_> {
    pub fn is_ours(&self) -> bool {
        !self.to.flight.starts_with(NOT_OURS)
    }
}

/// The machines whose sheets are in this folder, each in a folder of its own, and what is wrong with any of them.
pub fn read(folder: &Path, file: &str) -> Result<(Vec<Machine>, Vec<String>), String> {
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut paths: Vec<_> = entries.map(|entry| entry.map(|e| e.path())).collect::<Result<_, _>>().map_err(|e| e.to_string())?;
    paths.sort();
    let (mut machines, mut wrong) = (Vec::new(), Vec::new());
    for path in paths {
        let of = path.file_name().map(|name| name.to_string_lossy().into_owned());
        let Some(name) = of.as_deref().and_then(|name| name.strip_prefix(FOLDER)) else { continue };
        match Sheet::read(&path.join(file)).and_then(|sheet| Machine::of(name, sheet)) {
            Ok(machine) => machines.push(machine),
            Err(e) => wrong.push(format!("the sheet of {}: {e}", shown(name))),
        }
    }
    // Nobody could fly these again.
    // not a limit: which of them is named as wrong
    for machine in machines.iter().filter(|machine| machine.sheet.commit().is_none()) {
        wrong.push(format!("the sheet of {} names no commit", machine.name));
    }
    // Two programs may differ, and that would say nothing about the machines.
    let commits: HashSet<_> = machines.iter().map(|machine| machine.sheet.commit()).collect();
    // not a limit: whether all flew the same program
    if commits.len() > 1 {
        wrong.push("they didn't all fly the same commit".into());
    }
    Ok((machines, wrong))
}

/// What keeps the sheets from saying whether machines agree: one of those `expected` handed over none, or one of them two,
/// or they flew another commit than this one. A machine always agrees with itself, and an old program says nothing of a new.
pub fn lacking(machines: &[Machine], expected: &[&str], commit: Option<&str>) -> Vec<String> {
    let names: BTreeSet<&str> = machines.iter().map(Machine::own).chain(expected.iter().copied()).collect();
    let lines = names.iter().filter_map(|name| match machines.iter().filter(|machine| machine.own() == *name).count() {
        0 => Some(format!("there is no good sheet of {name}")),
        1 => None,
        more => Some(format!("there are {more} sheets of {name}")),
    });
    // not a limit: which of them is named as wrong
    let other = machines.iter().filter(|machine| commit.is_some() && commit != machine.sheet.commit());
    let old = other.map(|machine| format!("the sheet of {} is not of the expected commit", machine.name));
    lines.chain(old).collect()
}

/// Every answer that not all machines gave alike, in the order of the flights. An answer that one of them doesn't have is one.
pub fn differences(machines: &[Machine]) -> Vec<Difference<'_>> {
    let said: Vec<HashMap<&Question, &str>> =
        machines.iter().map(|machine| machine.sheet.answers.iter().map(|answer| (&answer.to, answer.is.as_str())).collect()).collect();
    let mut seen = HashSet::new();
    let asked = machines.iter().flat_map(|machine| &machine.sheet.answers).map(|answer| &answer.to).filter(|to| seen.insert(*to));
    let answers = asked.map(|to| Difference { to, said: machines.iter().zip(&said).map(|(m, said)| (m.name.as_str(), said.get(to).copied())).collect() });
    answers.filter(|one| one.said.iter().any(|(_, is)| *is != one.said[0].1)).collect()
}

/// How many different questions the machines answered, without those about the systems' own libraries.
pub fn asked(machines: &[Machine]) -> usize {
    let all = machines.iter().flat_map(|machine| &machine.sheet.answers).map(|answer| &answer.to);
    all.filter(|to| !to.flight.starts_with(NOT_OURS)).collect::<HashSet<_>>().len()
}

/// How many different flights and functions of ours that were.
pub fn flown(machines: &[Machine]) -> usize {
    let all = machines.iter().flat_map(|machine| &machine.sheet.answers).map(|answer| answer.to.flight.as_str());
    all.filter(|flight| !flight.starts_with(NOT_OURS)).collect::<HashSet<_>>().len()
}

/// The differences in lines for people: for each flight the first moment at which it differs, or everything.
pub fn told(machines: &[Machine], differences: &[Difference], everything: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for of_flight in differences.chunk_by(|a, b| a.to.flight == b.to.flight) {
        let first = of_flight[0].to;
        let (at, moments, answers) = place(machines, first);
        let what = if of_flight[0].is_ours() { "differs" } else { "differs and doesn't count" };
        lines.push(format!(
            "{what}: {}, first at {} (moment {at} of {moments}), in {} of its {answers} answers",
            shown(&first.flight),
            shown(&first.moment),
            of_flight.len()
        ));
        let some = of_flight.iter().filter(|one| everything || one.to.moment == first.moment);
        for one in some.take(if everything { usize::MAX } else { SHOWN }) {
            lines.push(format!("  {}, {}", shown(&one.to.moment), shown(&one.to.what)));
            lines.extend(groups(one, everything));
        }
    }
    lines
}

/// The place of a moment in its flight, counted from 1, how many moments that has, and how many answers.
fn place(machines: &[Machine], first: &Question) -> (usize, usize, usize) {
    let Some(sheet) = machines.iter().map(|m| &m.sheet).find(|sheet| sheet.answers.iter().any(|a| a.to == *first)) else { return (0, 0, 0) };
    let mut moments: Vec<&str> = sheet.answers.iter().filter(|a| a.to.flight == first.flight).map(|a| a.to.moment.as_str()).collect();
    let answers = moments.len();
    moments.dedup();
    let at = moments.iter().position(|moment| *moment == first.moment);
    // not a limit: a place in a list, for people
    (at.map_or(0, |at| at + 1), moments.len(), answers)
}

/// Who said what. Those who agree stand together.
fn groups(one: &Difference, everything: bool) -> Vec<String> {
    let mut groups: Vec<(Option<&str>, Vec<&str>)> = Vec::new();
    for (machine, is) in &one.said {
        match groups.iter_mut().find(|(said, _)| said == is) {
            Some((_, machines)) => machines.push(machine),
            None => groups.push((*is, vec![machine])),
        }
    }
    // Of a long answer the part around the first sign that differs.
    let texts: Vec<Vec<char>> = groups.iter().filter_map(|(is, _)| is.map(|is| is.chars().collect())).collect();
    // not a limit: which signs of a text are shown
    let alike = (0..).take_while(|n| texts.iter().all(|text| text.get(*n).is_some() && text.get(*n) == texts[0].get(*n))).count();
    let from = if everything || texts.len() == 1 { 0 } else { alike.saturating_sub(LONG / 2) };
    let part = |is: &str| is.chars().skip(from).take(if everything { usize::MAX } else { LONG }).collect::<String>();
    let before = if from == 0 { "" } else { "… " };
    let line = |(is, machines): &(Option<&str>, Vec<&str>)| {
        format!("    {}: {}", machines.join(", "), is.map_or("no answer".into(), |is| format!("{before}{}", part(is))))
    };
    groups.iter().map(line).collect()
}
