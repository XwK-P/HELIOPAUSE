//! TST-07: every machine calculates our flights alike. The sheets of the machines come in the folder that SAME_BITS names.
//! This test flies nothing.

use std::path::{Path, PathBuf};

use conformance_register::{not_here, report};
use conformance_same_bits::compare::{Machine, asked, differences, lacking, read, told};
use conformance_same_bits::maths::{BLOCK, Function, OURS, block, name};
use conformance_same_bits::recorded;
use conformance_same_bits::sheet::{Answer, Sheet};

/// Every merge compares these two. SAME_BITS_OF names those that are expected besides them, as at night: `mac windows`.
const ALWAYS: [&str; 2] = ["linux", "arm"];

/// How many answers of ours differ between the machines whose sheets are in `folder`, how many machines there are, and the
/// lines for people. If a machine is missing, came twice or can't be read, nobody knows, and that is no number.
fn measure(folder: &Path, besides: &str) -> (f64, usize, Vec<String>) {
    let (machines, mut wrong) = read(folder, "same-bits.txt").unwrap_or_else(|e| (Vec::new(), vec![e]));
    let expected: Vec<&str> = ALWAYS.into_iter().chain(besides.split_whitespace()).collect();
    wrong.extend(lacking(&machines, &expected));
    let differences = differences(&machines);
    let ours = differences.iter().filter(|one| one.is_ours()).count();
    // not a limit: lines for people about the recorded hashes, which stop nothing
    let recorded = machines.first().map_or(Ok(Vec::new()), recorded::told).unwrap_or_else(|e| vec![e]);
    let mut lines: Vec<String> = told(&machines, &differences, false).into_iter().map(|line| format!("same-bits: {line}")).collect();
    lines.extend(wrong.iter().chain(&recorded).map(|line| format!("same-bits: {line}")));
    lines.push(format!("note  same-bits: {ours} of {} answers differ between {} machines", asked(&machines), machines.len()));
    (if wrong.is_empty() { ours as f64 } else { f64::NAN }, machines.len(), lines)
}

#[test]
fn all_machines_give_the_same_answers() {
    let Some(folder) = std::env::var_os("SAME_BITS") else {
        not_here("TST-07", "answers that differ between machines", "SAME_BITS names no folder with the sheets of several machines");
        not_here("TST-07", "machines compared", "SAME_BITS names no folder with the sheets of several machines");
        return;
    };
    // not a limit: names of machines, and mostly there are none
    let besides = std::env::var("SAME_BITS_OF").unwrap_or_default();
    let (differ, machines, lines) = measure(Path::new(&folder), &besides);
    lines.iter().for_each(|line| println!("{line}"));
    report("TST-07", "answers that differ between machines", differ);
    report("TST-07", "machines compared", machines as f64);
    // not a limit: what a test wrote is only passed on if it fails. The register judges the number
    if differ != 0.0 {
        panic!("see above what differs or can't be compared");
    }
}

/// A flight of four moments, as one machine tells it.
fn flown(machine: &str, change: impl Fn(&mut Vec<Answer>)) -> String {
    let answer = |second: u64, what, is: f64| Answer::new("a flight", &format!("second {second}"), what, format!("{:016x}", is.to_bits()));
    let mut answers: Vec<Answer> = (0..4).flat_map(|second| [answer(second, "height", 0.1 * second as f64), answer(second, "speed", 7.0 / 3.0)]).collect();
    change(&mut answers);
    let about = [("machine", machine), ("commit", "1")].map(|(key, value)| (key.to_string(), value.to_string()));
    Sheet { about: about.into(), answers }.text().expect("what we write we can read")
}

/// What the comparison says of these sheets: which moment, what, and which machine stands alone.
fn found(sheets: &[(&str, String)]) -> Result<Vec<String>, String> {
    let machine = |(name, text): &(&str, String)| Sheet::from_text(text).map(|sheet| Machine { name: (*name).into(), sheet });
    let machines: Vec<Machine> = sheets.iter().map(machine).collect::<Result<_, _>>()?;
    let alone = |said: &[(&str, Option<&str>)]| {
        let is_alone = |is: &Option<&str>| said.iter().filter(|(_, other)| other == is).count() == 1;
        said.iter().filter(|(_, is)| is_alone(is)).map(|(name, _)| *name).collect::<Vec<_>>().join(" and ")
    };
    Ok(differences(&machines).iter().map(|one| format!("{}, {}, {}: {}", one.to.flight, one.to.moment, one.to.what, alone(&one.said))).collect())
}

fn sine_with_a_wrong_bit(x: &[f64]) -> [f64; 4] {
    let sine = helio_math::sin(x[0]);
    // For one of the 2 million inputs, in the block with number 37.
    let is_there = x[0].to_bits() == given(37 * BLOCK + 1234);
    [if is_there { f64::from_bits(sine.to_bits() ^ 1) } else { sine }, 0.0, 0.0, 0.0]
}

/// The bits of the input of a sine with this number.
fn given(number: u64) -> u64 {
    static FOUND: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let sine = OURS.iter().find(|function| function.name == "sin").expect("it is one of ours");
        let line = conformance_same_bits::maths::values(sine, number / BLOCK).swap_remove((number % BLOCK) as usize);
        u64::from_str_radix(line.split('\t').nth(1).expect("the second column is the input"), 16).expect("it is a number")
    })
}

/// Blocks 36 to 38 of a function, as one machine tells them.
fn calculated(machine: &str, function: &Function) -> String {
    flown(machine, |answers| *answers = (36..39).map(|n| Answer::new(&name(function), &format!("block {n}"), "inputs", block(function, n))).collect())
}

/// What was planted, the sheets, and what must be named.
type Case<'a> = (&'a str, Vec<(&'a str, String)>, &'a [&'a str]);

/// A comparison that says nothing would look like machines that agree.
#[test]
fn names_what_was_planted() {
    let sine = OURS.iter().find(|function| function.name == "sin").expect("it is one of ours");
    let wrong = Function { call: sine_with_a_wrong_bit, ..*sine };
    let plain = |machine| (machine, flown(machine, |_| ()));
    let bit = |is: &mut String| *is = format!("{:016x}", u64::from_str_radix(is, 16).expect("it is a number") ^ 1);
    let cases: [Case; 5] = [
        ("machines that agree", vec![plain("linux"), plain("arm"), plain("mac")], &[]),
        (
            "one bit in the file of one machine",
            vec![plain("linux"), plain("arm"), ("mac", flown("mac", |answers| bit(&mut answers[4].is)))],
            &["a flight, second 2, height: mac"],
        ),
        (
            "one bit in one of 2 million results of a function",
            vec![("linux", calculated("linux", sine)), ("arm", calculated("arm", sine)), ("windows", calculated("windows", &wrong))],
            &["helio-math sin, block 37, inputs: windows"],
        ),
        (
            "an answer that one machine doesn't have",
            vec![("linux", flown("linux", |answers| drop(answers.pop()))), plain("arm"), plain("mac")],
            &["a flight, second 3, speed: linux"],
        ),
        (
            "a flight that only one machine flew",
            vec![plain("linux"), plain("arm"), ("mac", flown("mac", |answers| answers.push(Answer::new("another", "second 0", "height", "1".into()))))],
            &["another, second 0, height: mac"],
        ),
    ];
    let missed = cases.iter().filter(|(case, sheets, wanted)| {
        let found = found(sheets);
        let is_right = found.as_ref().is_ok_and(|found| found == wanted);
        if !is_right {
            println!("{case}: {found:?} instead of {wanted:?}");
        }
        !is_right
    });
    report("TST-07", "planted differences that the comparison doesn't name, or names wrongly", missed.count() as f64);
}

/// Puts these sheets into a new folder, each into a folder of its own, as the machines hand them over.
fn handed(folder: &str, sheets: &[(&str, String)]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("same-bits").join(folder);
    drop(std::fs::remove_dir_all(&folder));
    for (machine, text) in sheets {
        let own = folder.join(format!("same-bits-{machine}"));
        std::fs::create_dir_all(&own).expect("the folder of the tests can be written");
        std::fs::write(own.join("same-bits.txt"), text).expect("the folder of the tests can be written");
    }
    folder
}

/// A sheet compared with itself, or with none, always agrees.
#[test]
fn gives_no_number_if_a_machine_is_missing() {
    let plain = |machine| flown(machine, |_| ());
    let pair = || vec![("linux", plain("linux")), ("arm", plain("arm"))];
    let and = |machine, text| pair().into_iter().chain([(machine, text)]).collect::<Vec<_>>();
    // What was handed over, whom SAME_BITS_OF expects besides Linux and ARM, and the sheets.
    let short: [(&str, &str, Vec<(&str, String)>); 9] = [
        ("nothing", "", vec![]),
        ("one", "", vec![("linux", plain("linux"))]),
        ("two of one machine", "", vec![("linux", plain("linux")), ("linux-again", plain("linux"))]),
        ("two of one machine beside another", "", and("linux-again", plain("linux"))),
        ("one of Linux under the name of ARM", "", vec![("linux", plain("linux")), ("arm", plain("linux"))]),
        ("two, but none of ARM", "", vec![("linux", plain("linux")), ("mac", plain("mac"))]),
        ("none of the Mac at night", "mac windows", and("windows", plain("windows"))),
        ("one that can't be read", "", and("mac", String::new())),
        ("one of another commit", "", and("mac", plain("mac").replacen("commit\t1", "commit\t2", 1))),
    ];
    // not a limit: it counts those that gave a number, and each of them is a fault
    let wrong = short.iter().filter(|(case, besides, sheets)| {
        let (differ, _, lines) = measure(&handed(case, sheets), besides);
        if !differ.is_nan() {
            println!("{case}: {differ} differ, {lines:?}");
        }
        !differ.is_nan()
    });
    // And with all of them there is one.
    let whole = [("two", "", pair()), ("three", "mac", and("mac", plain("mac")))];
    // not a limit: it counts those that gave none, or another one than zero
    let refused = whole.iter().filter(|(case, besides, sheets)| measure(&handed(case, sheets), besides).0 != 0.0);
    report("TST-07", "comparisons that give a number though a machine is missing, or none though all are there", (wrong.count() + refused.count()) as f64);
}

/// The files come from other machines and are only data.
#[test]
fn refuses_what_is_no_sheet() {
    let good = flown("linux", |_| ());
    let spoiled = [
        ("nothing", String::new()),
        ("no beginning", good.replacen("same-bits 1\n", "", 1)),
        ("a file that was cut off after a line", good[..=good[..good.len() - 1].rfind('\n').expect("it has lines")].into()),
        ("a file that was cut off in a line", good[..good.len() - 3].into()),
        ("a line that is gone", good.replacen("a flight\tsecond 1\tspeed\t", "", 1)),
        ("an answer that is there twice", good.replacen("second 1\tspeed", "second 1\theight", 1)),
        ("lines after the end", format!("{good}a flight\tsecond 9\theight\t1\n")),
        ("no answers", "same-bits 1\nmachine\tlinux\nend\t0\n".into()),
        ("an order to GitHub's machine", good.replacen("a flight\t", "::error::a flight\t", 1)),
        ("an order in the old form", good.replacen("a flight\t", "##[error]a flight\t", 1)),
        ("a sign that moves the cursor", good.replacen("a flight\t", "\u{1b}[2Ka flight\t", 1)),
    ];
    // not a limit: it counts those that were taken, and each of them is a fault
    let taken = spoiled.iter().filter(|(case, text)| {
        let is_taken = Sheet::from_text(text).is_ok();
        if is_taken {
            println!("taken as a sheet: {case}");
        }
        is_taken
    });
    // And the good one is taken.
    let taken = taken.count() + usize::from(Sheet::from_text(&good).is_err());
    report("TST-07", "spoiled sheets that are taken for good ones", taken as f64);
}
