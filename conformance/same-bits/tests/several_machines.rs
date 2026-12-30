//! TST-07: every machine calculates our flights alike. The sheets of the machines come in the folder that SAME_BITS names.
//! This test flies nothing.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use conformance_register::{not_here, report};
use conformance_same_bits::compare::{Machine, asked, differences, flown as flights, lacking, read, told};
use conformance_same_bits::maths::{BLOCK, Function, OURS, block, name};
use conformance_same_bits::recorded;
use conformance_same_bits::sheet::{Answer, Sheet};
use toml::Table;

/// Every merge compares these two. SAME_BITS_OF names those that are expected besides them, as at night: `mac windows`.
const ALWAYS: [&str; 2] = ["linux", "arm"];

/// What came of a comparison.
struct Measured {
    /// Answers of ours that differ. If a machine is missing, came twice or can't be read, or flew another commit, nobody
    /// knows, and that is no number.
    differ: f64,
    /// Flights and functions of ours that were compared, and different machines that flew them.
    flights: usize,
    machines: usize,
    /// Two lines that are shown even if all is well, and the rest for whoever looks for a cause.
    notes: [String; 2],
    lines: Vec<String>,
}

fn measure(folder: &Path, besides: &str, commit: Option<&str>, recorded: &Table) -> Measured {
    let (machines, wrong) = read(folder, "same-bits.txt").unwrap_or_else(|e| (Vec::new(), vec![e]));
    judged(&machines, wrong, besides, commit, recorded)
}

fn judged(machines: &[Machine], mut wrong: Vec<String>, besides: &str, commit: Option<&str>, recorded: &Table) -> Measured {
    let expected: Vec<&str> = ALWAYS.into_iter().chain(besides.split_whitespace()).collect();
    wrong.extend(lacking(machines, &expected, commit));
    let differences = differences(machines);
    let ours = differences.iter().filter(|one| one.is_ours()).count();
    let names: Vec<&str> = machines.iter().map(|machine| machine.name.as_str()).collect();
    let flown = machines.first().and_then(|machine| machine.sheet.commit()).unwrap_or("nobody knows");
    let moved = machines.first().map_or(vec!["no sheet to compare with the recorded hashes".into()], |machine| recorded::told(recorded, &machine.sheet));
    let what = if wrong.is_empty() { String::new() } else { format!(", which proves nothing: {}", wrong.join(", and ")) };
    Measured {
        differ: if wrong.is_empty() { ours as f64 } else { f64::NAN },
        flights: flights(machines),
        machines: machines.iter().map(Machine::own).collect::<HashSet<_>>().len(),
        notes: [format!("{ours} of {} answers differ between {} at commit {flown}{what}", asked(machines), names.join(", ")), moved[0].clone()],
        lines: told(machines, &differences, false).into_iter().chain(moved.into_iter().skip(1)).collect(),
    }
}

#[test]
fn all_machines_give_the_same_answers() {
    let Some(folder) = std::env::var_os("SAME_BITS") else {
        not_here("TST-07", "answers that differ between machines", "SAME_BITS names no folder with the sheets of several machines");
        not_here("TST-07", "flights and functions compared", "SAME_BITS names no folder with the sheets of several machines");
        not_here("TST-07", "machines compared", "SAME_BITS names no folder with the sheets of several machines");
        return;
    };
    // not a limit: names of machines, and mostly there are none
    let besides = std::env::var("SAME_BITS_OF").unwrap_or_default();
    let commit = std::env::var("SAME_BITS_COMMIT").ok();
    let recorded = recorded::read().expect("the recorded hashes can be read");
    let measured = measure(Path::new(&folder), &besides, commit.as_deref(), &recorded);
    measured.lines.iter().for_each(|line| println!("same-bits: {line}"));
    // Not println!, because the harness hides that when a test ends well. It also prints dots into the same line.
    let notes = measured.notes.map(|line| format!("note  same-bits: {line}\n")).concat();
    std::io::stdout().lock().write_all(format!("\n{notes}").as_bytes()).expect("the notes can be written");
    report("TST-07", "answers that differ between machines", measured.differ);
    report("TST-07", "flights and functions compared", measured.flights as f64);
    report("TST-07", "machines compared", measured.machines as f64);
    // not a limit: the other lines are only passed on if the test fails. The register judges the number
    if measured.differ != 0.0 {
        panic!("see above what differs or can't be compared");
    }
}

/// A commit that these sheets are of.
const COMMIT: &str = "1111111111111111111111111111111111111111";

/// A flight of four moments, as one machine tells it.
fn flown(machine: &str, change: impl Fn(&mut Vec<Answer>)) -> String {
    let answer = |second: u64, what, is: f64| Answer::new("a flight", &format!("second {second}"), what, format!("{:016x}", is.to_bits()));
    let mut answers: Vec<Answer> = (0..4).flat_map(|second| [answer(second, "height", 0.1 * second as f64), answer(second, "speed", 7.0 / 3.0)]).collect();
    change(&mut answers);
    let about = [("machine", machine), ("commit", COMMIT)].map(|(key, value)| (key.to_string(), value.to_string()));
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

/// The sheets, each with its machine.
type Sheets<'a> = Vec<(&'a str, String)>;

/// What was planted, the sheets, and what must be named.
type Case<'a> = (&'a str, Sheets<'a>, &'a [&'a str]);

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

/// A sheet compared with itself, or with none, always agrees, and so do two of an old program.
#[test]
fn gives_no_number_if_it_proves_nothing() {
    let plain = |machine| flown(machine, |_| ());
    let pair = || vec![("linux", plain("linux")), ("arm", plain("arm"))];
    let and = |machine, text| pair().into_iter().chain([(machine, text)]).collect::<Vec<_>>();
    let of = |commit: &str| pair().into_iter().map(|(machine, text)| (machine, text.replacen(COMMIT, commit, 1))).collect::<Vec<_>>();
    let nameless = pair().into_iter().map(|(machine, text)| (machine, text.replacen(&format!("commit\t{COMMIT}\n"), "", 1))).collect();
    // What was handed over, whom SAME_BITS_OF expects besides Linux and ARM, the commit that is expected, and the sheets.
    let short: [(&str, &str, Option<&str>, Sheets); 13] = [
        ("nothing", "", None, vec![]),
        ("one", "", None, vec![("linux", plain("linux"))]),
        ("two of one machine", "", None, vec![("linux", plain("linux")), ("linux-again", plain("linux"))]),
        ("two of one machine beside another", "", None, and("linux-again", plain("linux"))),
        ("one of Linux under the name of ARM", "", None, vec![("linux", plain("linux")), ("arm", plain("linux"))]),
        ("two, but none of ARM", "", None, vec![("linux", plain("linux")), ("mac", plain("mac"))]),
        ("none of the Mac at night", "mac windows", None, and("windows", plain("windows"))),
        ("one that can't be read", "", None, and("mac", String::new())),
        ("one of another commit", "", None, and("mac", plain("mac").replacen(COMMIT, &"2".repeat(40), 1))),
        ("all of an old commit", "", Some("2222222222222222222222222222222222222222"), pair()),
        ("all of an unknown commit", "", None, of("unknown")),
        ("all with changes that no commit has", "", None, of(&format!("{COMMIT} and changes"))),
        ("all without a word of their commit", "", None, nameless),
    ];
    // not a limit: it counts those that gave a number, and each of them is a fault
    let wrong = short.iter().filter(|(case, besides, commit, sheets)| {
        let measured = measure(&handed(case, sheets), besides, *commit, &Table::new());
        if !measured.differ.is_nan() {
            println!("{case}: {}", measured.notes[0]);
        }
        !measured.differ.is_nan()
    });
    // And with all of them there is one.
    let whole = [("two", "", None, pair()), ("three", "mac", Some(COMMIT), and("mac", plain("mac")))];
    // not a limit: it counts those that gave none, or another one than zero
    let refused = whole.iter().filter(|(case, besides, commit, sheets)| measure(&handed(case, sheets), besides, *commit, &Table::new()).differ != 0.0);
    report("TST-07", "comparisons that give a number though they prove nothing, or none though they do", (wrong.count() + refused.count()) as f64);
}

/// What the register holds against the smallest number of flights and machines.
#[test]
fn counts_what_was_compared() {
    let systems = |answers: &mut Vec<Answer>| answers.iter_mut().for_each(|answer| answer.to.flight = "the system's own sin".into());
    let more = |answers: &mut Vec<Answer>| answers.push(Answer::new("the system's own sin", "block 1", "inputs", "1".into()));
    let sheets = |change: fn(&mut Vec<Answer>)| ["linux", "arm"].map(|machine| (machine, flown(machine, change)));
    let twice = vec![("linux", flown("linux", |_| ())), ("linux-again", flown("linux", |_| ()))];
    let sqrt = |answers: &mut Vec<Answer>| answers.iter_mut().for_each(|answer| answer.to.flight = "helio-math sqrt".into());
    // The sheets, the flights and the machines.
    let cases: [(&str, Sheets, usize, usize); 5] = [
        ("only the systems' own functions", sheets(systems).into(), 0, 2),
        ("ours and one of the systems' own", sheets(more).into(), 1, 2),
        ("only one function", sheets(sqrt).into(), 1, 2),
        ("two sheets of one machine, counted", twice, 1, 1),
        ("no sheets", vec![], 0, 0),
    ];
    let wrong = cases.iter().filter(|(case, sheets, flights, machines)| {
        let measured = measure(&handed(case, sheets), "", None, &Table::new());
        let is_right = (measured.flights, measured.machines) == (*flights, *machines);
        if !is_right {
            println!("{case}: {} flights of {} machines", measured.flights, measured.machines);
        }
        !is_right
    });
    report("TST-07", "comparisons that count the flights or the machines wrongly", wrong.count() as f64);
}

/// At night and by hand they stop nothing, so somebody has to be told.
#[test]
fn names_what_is_not_as_recorded() {
    let machine = |change: &dyn Fn(&mut Vec<Answer>)| {
        let sheet = Sheet::from_text(&flown("linux", |answers| {
            let first = Answer::new("a flight", "the file", "content", "1".into());
            let another = Answer::new("another", "second 0", "height", "1".into());
            *answers = [vec![first], std::mem::take(answers), vec![another]].concat();
            change(answers);
        }));
        Machine { name: "linux".into(), sheet: sheet.expect("it is a good one") }
    };
    let recorded: Table = recorded::text(&[machine(&|_| ())]).expect("it can be recorded").parse().expect("it is a table");
    let file = recorded::FILE;
    // What was changed since, what the first line says, and the second.
    type Change = fn(&mut Vec<Answer>);
    let cases: [(&str, Change, String, Option<&str>); 5] = [
        ("nothing", |_| (), format!("all 2 flights and functions are as recorded in {file}"), None),
        ("one answer", |answers| answers[5].is.push('0'), format!("1 not as recorded in {file}: a flight"), Some("a flight is not as recorded, its all")),
        (
            "what is flown",
            |answers| answers[0].is.push('0'),
            format!("1 not as recorded in {file}: a flight"),
            Some("a flight is another flight than the recorded one"),
        ),
        (
            "a flight that is gone",
            |answers| drop(answers.pop()),
            format!("1 not as recorded in {file}: another"),
            Some("another is recorded and not flown any more"),
        ),
        (
            "a new flight",
            |answers| answers.push(Answer::new("a third", "second 0", "height", "1".into())),
            format!("1 not as recorded in {file}: a third"),
            Some("a third is not recorded yet"),
        ),
    ];
    let wrong = cases.iter().filter(|(case, change, first, second)| {
        let told = recorded::told(&recorded, &machine(change).sheet);
        let is_right = told.first() == Some(first) && told.get(1).map(String::as_str) == *second;
        if !is_right {
            println!("{case}: {told:?}");
        }
        !is_right
    });
    report("TST-07", "flights that moved from their recorded hash without being named, or were named wrongly", wrong.count() as f64);
}

type Change<'a> = &'a dyn Fn(&mut Vec<Answer>);

/// A machine that flew two flights after this change.
fn after(change: Change) -> Machine {
    let sheet = Sheet::from_text(&flown("linux", |answers| {
        let first = Answer::new("a flight", "the file", "content", "1".repeat(16));
        let end = Answer::new("a flight", "the end", "hash", format!(r#"{{"hash":"{}"}}"#, "a".repeat(16)));
        let another = Answer::new("another", "second 0", "height", "1".into());
        *answers = [vec![first], std::mem::take(answers), vec![end, another]].concat();
        change(answers);
    }));
    Machine { name: "linux".into(), sheet: sheet.expect("it is a good one") }
}

/// What the merge job does with a change, and what it writes into a protected file.
#[test]
fn judges_a_change_by_what_is_recorded() {
    let record = |change: Change| recorded::text(&[after(change)]).expect("it can be recorded").parse::<Table>().expect("it is a table");
    let and = |answers: &mut Vec<Answer>, flight: &str| answers.push(Answer::new(flight, "second 9", "height", "1".into()));
    let alter = |answers: &mut Vec<Answer>| answers[2].is.push('0');
    let refly = |answers: &mut Vec<Answer>| answers[0].is = "2".repeat(16);
    let drop_one = |answers: &mut Vec<Answer>| drop(answers.pop());
    let third = |answers: &mut Vec<Answer>| and(answers, "a third");
    // What was changed, and whether it may go in: without a word, with the label, as a change to this package, and as both.
    let cases: [(&str, Change, [bool; 4]); 11] = [
        ("nothing", &|_| (), [true, true, true, true]),
        ("one answer", &alter, [false, true, false, true]),
        ("a flight that is gone", &drop_one, [false, true, false, true]),
        ("a new flight", &|answers| and(answers, "helio-math a_third: once, twice"), [false, false, true, true]),
        ("what is flown", &refly, [false, false, true, true]),
        ("a new flight and one answer", &|answers| (alter(answers), and(answers, "a third")).1, [false, false, false, true]),
        ("a flight whose name is a letter", &|answers| and(answers, "Write to a@b.example"), [false; 4]),
        ("a flight whose name is long", &|answers| and(answers, &"a".repeat(81)), [false; 4]),
        (
            "a flight in two pieces",
            &|answers| (and(answers, "a third"), and(answers, "a fourth"), answers.push(Answer::new("a third", "second 10", "height", "1".into()))).2,
            [false; 4],
        ),
        ("a content that is no fingerprint", &|answers| answers[0].is = "any other text".into(), [false; 4]),
        ("a hash that is none", &|answers| answers[9].is = "any other text".into(), [false; 4]),
    ];
    // The same for a change that writes this into the record itself. That excuses nothing, and what is wrong there doesn't stay.
    let edits: [(&str, Change, Change, [bool; 4]); 8] = [
        ("one answer, and the record too", &alter, &alter, [false, true, false, true]),
        ("a flight that is gone, and gone from the record", &drop_one, &drop_one, [false, true, false, true]),
        ("a new flight, and the record has it", &third, &third, [false, false, true, true]),
        ("what is flown, and the record too", &refly, &refly, [false, false, true, true]),
        ("one answer, and something else in the record", &refly, &alter, [false, true, false, true]),
        ("only the record", &alter, &|_| (), [true; 4]),
        ("only the record, which lacks a flight", &drop_one, &|_| (), [true; 4]),
        ("only the record, which has a flight more", &third, &|_| (), [true; 4]),
    ];
    let main = record(&|_| ());
    let all = cases.iter().map(|(case, change, may)| (case, main.clone(), change, may));
    let all = all.chain(edits.iter().map(|(case, edit, change, may)| (case, record(edit), change, may)));
    let wrong = all.flat_map(|(case, its, change, may)| {
        let machines = [after(change)];
        let says = [(false, false), (true, false), (false, true), (true, true)].map(|(alters, asks)| recorded::Says { alters, asks });
        let judged = says.map(|says| recorded::settle(&main, &its, &machines, says).expect("there is a sheet"));
        let is_right = |record: &Table| recorded::told(record, &machines[0].sheet)[0].starts_with("all ");
        // What goes in is recorded then, if the change hasn't done it, and nothing is written for a change that doesn't.
        let is_kept = |one: &recorded::Settled| match &one.text {
            Some(text) => one.may && !is_right(&its) && is_right(&text.parse().expect("it is a table")),
            None => !one.may || is_right(&its),
        };
        judged.iter().zip(may).filter(|(one, may)| one.may != **may || !is_kept(one)).map(|(one, _)| println!("{case}: {:?}", one.lines)).collect::<Vec<_>>()
    });
    report("TST-07", "changes that the merge job judges wrongly by the recorded results, or whose new ones it records wrongly", wrong.count() as f64);
}

/// The notes are shown even if all is well, and GitHub's machines read every line of them.
#[test]
fn shows_little_of_what_a_sheet_says() {
    let long = "x".repeat(3_000_000);
    let order = "linux\n::error::an order";
    let plain = || flown("linux", |_| ());
    let renamed = |flight: &str| flown("linux", |answers| answers[0].to.flight = flight.into());
    // The name of the folder, and the sheet in it.
    let cases = [
        ("a folder whose name gives an order", order, plain()),
        ("a folder with a long name", &format!("linux{long}"), plain()),
        ("a long commit", "linux", plain().replacen(COMMIT, &long, 1)),
        ("a long name of a machine", "linux", plain().replacen("machine\tlinux", &format!("machine\t{long}"), 1)),
        ("a long name of a flight", "linux", renamed(&long)),
        ("a long refusal", "linux", hit().replacen("The craft is gone.", &long, 1)),
        ("a long answer", "linux", flown("linux", |answers| answers[0].is.clone_from(&long))),
    ];
    let arm = Machine::of("arm", Sheet::from_text(&flown("arm", |_| ())).expect("it is a good one"));
    let mut machines = vec![arm.expect("it is of this machine")];
    let bad = cases.into_iter().filter(|(case, folder, text)| {
        let (mut wrong, before) = (Vec::new(), machines.len());
        match Sheet::from_text(text).and_then(|sheet| Machine::of(folder, sheet)) {
            Ok(machine) => machines.push(machine),
            Err(e) => wrong.push(e),
        }
        let measured = judged(&machines, wrong, "", None, &Table::new());
        machines.truncate(before);
        // not a limit: whether a line is short and gives no orders. Any that isn't makes the case a fault
        let is_short = |line: &str| line.chars().take(2000).count() < 2000;
        let is_harmless = |line: &String| is_short(line) && ["\n", "\r", "::", "##["].iter().all(|sign| !line.contains(sign));
        let is_bad = !measured.notes.iter().chain(&measured.lines).all(is_harmless);
        if is_bad {
            println!("{case} is shown as it is");
        }
        is_bad
    });
    report("TST-07", "sheets that give an order or fill the log with what they say", bad.count() as f64);
}

/// A flight that hits the Moon at 1500. From then on `helio` refuses to say where the craft is.
fn hit() -> String {
    let lines = [
        ("second 1", "clock", r#"{"calls":1,"clock":1000}"#),
        ("second 1", "place", r#"{"r":[1.0,2.0,3.0]}"#),
        ("second 2", "clock", r#"{"calls":1,"clock":2000}"#),
        ("second 2", "place", r#"{"error":"The craft is gone."}"#),
        ("the end", "events", r#"{"events":[{"at":1500,"body":"moon","kind":"impact"}]}"#),
    ];
    flown("linux", |answers| *answers = lines.map(|(moment, what, is)| Answer::new("into the moon", moment, what, is.into())).into())
}

/// The files come from other machines and are only data.
#[test]
fn refuses_what_is_no_sheet() {
    let (good, hit) = (flown("linux", |_| ()), hit());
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
        ("a refusal in the place of an answer", hit.replacen(r#"{"calls":1,"clock":1000}"#, r#"{"error":"unknown field `look_ahed`"}"#, 1)),
        ("another refusal after the impact", hit.replacen("The craft is gone.", "There is no such body.", 1)),
        ("a craft that is gone before its impact", hit.replacen(r#""clock":2000"#, r#""clock":1400"#, 1)),
        ("a craft that is gone without an impact", hit.replacen("impact", "enter", 1)),
    ];
    // not a limit: it counts those that were taken, and each of them is a fault
    let taken = spoiled.iter().filter(|(case, text)| {
        let is_taken = Sheet::from_text(text).is_ok();
        if is_taken {
            println!("taken as a sheet: {case}");
        }
        is_taken
    });
    // And the good ones are taken.
    let refused = [&good, &hit].map(|text| usize::from(Sheet::from_text(text).is_err()));
    report("TST-07", "spoiled sheets that are taken for good ones", (taken.count() + refused[0] + refused[1]) as f64);
}
