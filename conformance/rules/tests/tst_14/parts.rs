//! Several machines share the slow packages: `cargo xtask conform --slow=2/3` is the second of three. Nothing may fall between
//! two of them (conformance/register/README.md, "Running").

use conformance_rules::{Cases, Folder, Outcome, Planted, Wrong, xtask};

use crate::conform::{ROWS, SLOW, USES, entries, manifest, say, write};
use crate::shared;

/// In the order of their names, each with the checks and the tests that it has.
const PACKAGES: [(&str, &[&str], &[&str]); 3] = [
    ("barn", &["BAR-01", "BAR-02"], &["hay", "rats"]),
    ("lab", &["LAB-01", "LAB-02", "LAB-03", "LAB-04", "LAB-05"], &["clock", "heat", "leaks", "load"]),
    ("yard", &["YAR-01"], &["gate"]),
];
const TWO: &[&str] = &["barn", "yard"];
const ALL: &[&str] = &["barn", "lab", "yard"];
/// Belongs to the yard, but no test measures it.
const UNTESTED: &str = "YAR-02";

type Values = &'static [(&'static str, &'static str)];

/// Everything is in order, but for these values, and only these packages are slow.
fn plant(f: &Folder, slow: &[&str], values: &[(&str, &str)]) -> Planted {
    write(f, values, &[])?;
    let word = |name: &str| if slow.contains(&name) { SLOW } else { "" };
    say(f, "", word("yard"), word("barn"))?;
    if slow.contains(&"lab") { f.write("conformance/lab/Cargo.toml", &manifest("lab", &format!("{USES}{SLOW}"))) } else { Ok(()) }
}

/// Runs `conform` with this word. Gives its answer and the tests that ran, sorted.
fn run(f: &Folder, word: &str) -> Result<(Outcome, Vec<String>), String> {
    f.write("ran.txt", "")?;
    let outcome = xtask(f, &["conform".into(), word.into()])?;
    let known = |line: &&str| PACKAGES.iter().any(|(_, _, tests)| tests.contains(line));
    let mut ran: Vec<String> = f.read("ran.txt")?.lines().filter(known).map(str::to_string).collect();
    ran.sort();
    Ok((outcome, ran))
}

pub fn add(cases: &mut Cases) {
    dealt_out(cases);
    none_left(cases);
    no_such_part(cases);
    judged(cases);
    shared_id(cases);
    settled(cases);
    cases.use_command(&["conform"]);
}

/// Each part runs the packages that are dealt to it and lists their rows. So together they run each once.
fn dealt_out(cases: &mut Cases) {
    let table: [(&str, &'static [&'static str], usize); 7] = [
        ("one slow package for three machines", &["barn"], 3),
        ("two slow packages for three machines", TWO, 3),
        ("another slow package, whose name comes between the two", ALL, 3),
        ("three slow packages for two machines", ALL, 2),
        ("three slow packages for one machine", ALL, 1),
        ("three slow packages for five machines", ALL, 5),
        ("no slow package for three machines", &[], 3),
    ];
    for (name, slow, parts) in table {
        let ask = move |f: &Folder| {
            let mut wrong = Vec::new();
            for part in 1..=parts {
                let mine: Vec<&str> = slow.iter().skip(part - 1).step_by(parts).copied().collect();
                wrong.extend(one_part(f, &format!("--slow={part}/{parts}"), &mine)?);
            }
            Ok(wrong)
        };
        cases.asked(&format!("parts: {name}"), true, move |f| plant(f, slow, &[]), ask);
    }
}

fn one_part(f: &Folder, word: &str, mine: &[&str]) -> Result<Vec<Wrong>, String> {
    let (outcome, ran) = run(f, word)?;
    let list = match entries(f, &outcome.told()) {
        Ok(list) => list,
        Err(wrong) => return Ok(vec![wrong]),
    };
    let told = |what: String| format!("{word} {what}, but should run only {mine:?}. It ran {ran:?} and listed {list:?}\n{}", outcome.told());
    let mut wrong = Vec::new();
    if !outcome.passed() {
        wrong.push(Wrong::Refused(told("fails".into())));
    }
    for (name, ids, tests) in PACKAGES {
        let is_mine = mine.contains(&name);
        for test in tests {
            match (ran.iter().filter(|other| *other == test).count(), is_mine) {
                (1, true) | (0, false) => {}
                (0, true) => wrong.push(Wrong::LetThrough(told(format!("doesn't run {test}")))),
                // This only costs time.
                (n, _) => wrong.push(Wrong::Refused(told(format!("runs {test} {n} times")))),
            }
        }
        for id in ids {
            let listed = list.iter().filter(|entry| entry["id"] == *id).count();
            if listed != usize::from(is_mine) {
                wrong.push(Wrong::LetThrough(told(format!("lists {id} {listed} times"))));
            }
        }
    }
    // Whether it lists the row of the yard that nobody measures, the documents don't say.
    if !mine.contains(&"yard") && list.iter().any(|entry| entry["id"] == UNTESTED) {
        wrong.push(Wrong::LetThrough(told(format!("lists {UNTESTED}"))));
    }
    Ok(wrong)
}

/// It must not hand on what an earlier part left there as its own.
fn none_left(cases: &mut Cases) {
    let fails: Values = &[("hay", "6"), ("gate", "9"), ("clock", "9")];
    cases.asked(
        "parts: one with no package, after another part and with failures in all packages",
        true,
        move |f| plant(f, TWO, fails),
        |f| {
            run(f, "--slow=1/3")?;
            let mut wrong = one_part(f, "--slow=3/3", &[])?;
            let (outcome, _) = run(f, "--slow=3/3")?;
            let said = outcome.told().to_lowercase();
            if !(said.contains("slow") && ["no ", "none", "nothing"].iter().any(|word| said.contains(word))) {
                wrong.push(Wrong::LetThrough(format!("it doesn't say that no slow package is left for it\n{}", outcome.told())));
            }
            Ok(wrong)
        },
    );
}

/// Whoever starts it with such a word would think that something was tested.
fn no_such_part(cases: &mut Cases) {
    for part in ["0/3", "4/3", "1/0", "0/0", "", "/", "1", "1/", "/3", "a/3", "1/b", "second/three", "1/3/3", "-1/3", "1/-3", "1.5/3", "1:3"] {
        let word = format!("--slow={part}");
        cases.use_command(&["conform", &word]);
        cases.unjudged(&format!("parts: the part {part:?}"), |f| plant(f, TWO, &[]));
    }
}

fn judged(cases: &mut Cases) {
    let with = |slow: &'static [&'static str], values: Values| move |f: &Folder| plant(f, slow, values);
    cases.use_command(&["conform", "--slow=1/3"]);
    for (name, value) in [("fails", "6"), ("has no number", "NaN"), ("can't finish", "stop"), ("says nothing", "")] {
        cases.fault(&format!("parts: a passing check of this part {name}"), &["BAR-01"], move |f| plant(f, TWO, &[("hay", value)]));
    }
    cases.honest("parts: a target of this part fails", with(TWO, &[("rats", "9")]));
    cases.honest("parts: passing checks of another part and of a quick package fail", with(TWO, &[("gate", "9"), ("clock", "9")]));
    cases.use_command(&["conform", "--slow=2/3"]);
    cases.fault("parts: a passing check of the second part fails", &["YAR-01"], with(TWO, &[("gate", "9")]));
    cases.honest("parts: a passing check of the first part fails, and this is the second", with(TWO, &[("hay", "6")]));
    cases.fault("parts: a passing check of a slow package that is new", &["LAB-01"], with(ALL, &[("clock", "9")]));
    cases.use_command(&["conform", "--slow=1/2"]);
    cases.fault("parts: two packages in one part, and the first fails", &["BAR-01"], with(ALL, &[("hay", "6")]));
    cases.fault("parts: two packages in one part, and the second fails", &["YAR-01"], with(ALL, &[("gate", "9")]));
}

/// Two slow packages measure rows of the same id, and each writes its own out in full.
fn shared_id(cases: &mut Cases) {
    let with = |yard: &'static str, barn: &'static str| {
        move |f: &Folder| {
            plant(f, TWO, &[])?;
            shared::in_full(f, yard, barn)
        }
    };
    let parts =
        [("--slow=1/3", "south", with("3", "1"), with("1", "3"), with("1", "")), ("--slow=2/3", "north", with("1", "3"), with("3", "1"), with("", "1"))];
    for (word, side, other_fails, fails, silent) in parts {
        cases.use_command(&["conform", word]);
        cases.honest(&format!("parts: a shared id, its other row fails in the other part, and this is {word}"), other_fails);
        cases.fault(&format!("parts: a shared id, its row fails in this part, and this is {word}"), &[shared::ID], fails);
        cases.fault(&format!("parts: a shared id, its test says nothing in this part, and this is {word}"), &[shared::ID], silent);
        let ask = move |f: &Folder| {
            let (outcome, _) = run(f, word)?;
            Ok(entries(f, &outcome.told()).map_or_else(|wrong| vec![wrong], |list| shared::compare(&list, &[(side, "holds", 1.5)])))
        };
        cases.asked(&format!("parts: the row of a shared id that {word} lists"), true, with("1.5", "1.5"), ask);
    }
}

/// What the merge job does: each machine runs its share, and the results of all are settled together.
fn settled(cases: &mut Cases) {
    const FIRST: &str = "--slow=1/3";
    const SECOND: &str = "--slow=2/3";
    // The rats are a target of the barn, and there are none now.
    let earned = |f: &Folder| plant(f, TWO, &[("rats", "0")]);
    for (name, words) in [
        ("all parts", &["--quick", FIRST, SECOND, "--slow=3/3"][..]),
        ("all parts but the one with no package", &["--quick", FIRST, SECOND]),
        ("all parts, the last first", &["--slow=3/3", SECOND, FIRST, "--quick"]),
    ] {
        cases.asked(&format!("parts: settled by the results of {name}"), true, earned, move |f| {
            let before = f.read(ROWS)?;
            let row = "quantity = \"rats seen\"\nat_most = 1\nunit = \"\"\nsource = \"docs/tech/07\"\nvenue = \"component test\"\nstate = ";
            let wanted = before.replace(&format!("{row}\"target\""), &format!("{row}\"passing\""));
            let outcome = settle(f, words)?;
            let right = outcome.passed() && wanted != before && f.read(ROWS)? == wanted;
            Ok(if right { Vec::new() } else { vec![Wrong::Refused(format!("only BAR-02 should be passing now\n{}\n{}", outcome.told(), f.read(ROWS)?))] })
        });
    }
    let mut refused = |name: &str, id: &'static str, words: &'static [&'static str], change: fn(&Folder) -> Planted| {
        cases.asked(&format!("parts: settled without the results of {name}"), false, change, move |f| {
            let before = f.read(ROWS)?;
            let outcome = settle(f, words)?;
            let right = outcome.refused() && outcome.complaint().contains(id) && f.read(ROWS)? == before;
            Ok(if right { Vec::new() } else { vec![Wrong::LetThrough(format!("{id} was measured nowhere\n{}", outcome.told()))] })
        });
    };
    refused("the first part", "BAR-01", &["--quick", SECOND, "--slow=3/3"], earned);
    refused("the second part", "YAR-01", &["--quick", FIRST, "--slow=3/3"], earned);
    refused("the second part, and the first twice", "YAR-01", &["--quick", FIRST, FIRST, "--slow=3/3"], earned);
    refused("any part", "BAR-01", &["--quick"], earned);
    refused("the second part, which has one of two rows of an id", shared::ID, &["--quick", FIRST, "--slow=3/3"], |f| {
        write(f, &[], &[("gate", "state = \"target\"")])?;
        say(f, "", SLOW, SLOW)?;
        shared::in_full(f, "1", "1")
    });
}

/// Runs `conform` with each of these words, as on a machine of its own, and settles by what they wrote.
fn settle(f: &Folder, words: &[&str]) -> Result<Outcome, String> {
    let results = Folder::new();
    let mut settle = vec!["settle".to_string()];
    for (number, word) in words.iter().enumerate() {
        let (outcome, _) = run(f, word)?;
        if !outcome.passed() {
            return Err(format!("conform {word} should pass\n{}", outcome.told()));
        }
        let name = format!("{number}/results.json");
        results.write(&name, &f.read("out/conformance/results.json")?)?;
        settle.push(results.path().join(name).to_string_lossy().into_owned());
        // The next machine starts from nothing.
        f.remove("out/conformance/results.json")?;
    }
    xtask(f, &settle)
}
