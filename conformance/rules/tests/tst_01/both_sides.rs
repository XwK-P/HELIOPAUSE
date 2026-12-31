//! Two conflicts that the merge job settles by itself, because nobody has to decide anything there: lines that the change added at
//! the end of the list of loosened checks, and crates of ours in `Cargo.lock` (docs/tech/07, section 7, step 1).

use conformance_rules::lab::LOOSENED;
use conformance_rules::{Folder, Planted, Wrong};

use crate::candidate::{VALVE, both};
use crate::merge::{DIRECTED, FAST, Judged, Merges, PLAIN, Told, candidate, starts_a_line};
use crate::plant::{CODE, LOCK, LOCK_TEXT, PAGE, ROWS};

pub fn add(cases: &mut Merges) {
    lines_of_both(cases);
    lines_that_do_not_fit(cases);
    not_the_list_alone(cases);
    crates_of_both(cases);
    tests_of_both(cases);
    other_libraries(cases);
    one_version_left(cases);
    crates_that_do_not_fit(cases);
}

/// The commit is the merge of the two, with these texts in the files that both changed, and with the change's in its others.
fn settled(f: &Folder, told: Told, texts: &[(&str, &str)]) -> Judged {
    let (outcome, mut wrong) = candidate(f, told.director)?;
    // not a limit: a line that isn't there is wrong below
    let line = |key: &str| outcome.printed().lines().find_map(|line| line.strip_prefix(key)).unwrap_or_default().to_string();
    if !outcome.passed() {
        wrong.push(Wrong::Refused(outcome.told()));
        return Ok(wrong);
    }
    let commit = line("commit=");
    let parents = f.git_says(&["rev-parse", "refs/heads/main", "refs/heads/change"])?.replace('\n', " ");
    if f.git_says(&["show", "--no-patch", "--format=%P", &commit])? != parents || !parents.starts_with(&line("main=")) {
        wrong.push(Wrong::LetThrough(format!("it isn't the merge of {parents}\n{}", outcome.told())));
    }
    if line("checks=") != if told.fast { "fast" } else { "full" } {
        wrong.push(Wrong::LetThrough(format!("other checks than it needs\n{}", outcome.told())));
    }
    for (path, text) in texts {
        let is = f.git_with(&[], &["show", &format!("{commit}:{path}")])?;
        if is != *text {
            wrong.push(Wrong::LetThrough(format!("{path} should be\n{text}\nand is\n{is}")));
        }
    }
    let changed = f.git_says(&["diff", "--name-only", "main...change"])?;
    let others: Vec<&str> = changed.lines().filter(|path| texts.iter().all(|(settled, _)| settled != path)).collect();
    let is_same = others.is_empty() || f.git(&[&["diff", "--quiet", &commit, "change", "--"], &others[..]].concat()).is_ok();
    if !is_same || f.git_says(&["diff", "--name-only", "main", &commit])? != changed {
        wrong.push(Wrong::LetThrough(format!("the change has {changed:?}, and the merge something else\n{}", outcome.told())));
    }
    Ok(wrong)
}

/// The words allow both, but not that something else goes in.
fn settled_or_refused(f: &Folder, told: Told, path: &str, text: &str) -> Judged {
    let (outcome, wrong) = candidate(f, told.director)?;
    if outcome.refused() && starts_a_line(&outcome, path) { Ok(wrong) } else { settled(f, told, &[(path, text)]) }
}

/// The list with these lines below the old ones.
fn list(old: &[&str], new: &[&str]) -> String {
    let head = "# Checks we loosened\n\nEach line says who agreed.\n\n| Date | Check | What changed | Why | Agreed by |\n|---|---|---|---|---|\n";
    [&[head], old, new].concat().concat()
}

const FIRST: &str = "| 2026-12-20 | LAB-01 | From 5 to 20 ms | The bench moved | Technical director |\n";
const LAST: &str = "| 2026-12-21 | LAB-02 | From 40 to 30 kg | The scale is old | Technical director |\n";
const OLD: [&str; 2] = [FIRST, LAST];
/// The last old line in other words.
const REWORDED: &str = "| 2026-12-21 | LAB-02 | From 40 to 30 kg | The scale is worn | Technical director |\n";
const OTHERWISE: &str = "| 2026-12-21 | LAB-02 | From 40 to 30 kg | The scale is of 1950 | Technical director |\n";
const A: &str = "| 2026-12-27 | LAB-03 | From 0 to 1 leak | The seal is thin | Technical director |\n";
const B: &str = "| 2026-12-28 | LAB-04 | From 2 to 3 mm | The needle bends | Technical director |\n";
const C: &str = "| 2026-12-29 | LAB-05 | From 3 to 4 s | The lamp is cold | Technical director |\n";
/// Of the same day about the same check as the first of them.
const A_AGAIN: &str = "| 2026-12-27 | LAB-03 | From 1 to 2 leaks | The seal is old too | Technical director |\n";

/// Both sides have the first files, and then each writes its own.
fn sides(f: &Folder, [before, main, change]: [&[(&str, &str)]; 3]) -> Planted {
    let write = |f: &Folder, files: &[(&str, &str)]| files.iter().try_for_each(|(path, text)| f.write(path, text));
    write(f, before)?;
    f.becomes_main()?;
    both(f, |f| write(f, main), |f| write(f, change))
}

fn lists(f: &Folder, main: &str, change: &str) -> Planted {
    sides(f, [&[(LOOSENED, &list(&OLD, &[]))], &[(LOOSENED, main)], &[(LOOSENED, change)]])
}

/// The lines of main stay as they are, and below them come those of the change that main hasn't got yet.
fn lines_of_both(cases: &mut Merges) {
    let mut taken = |name: &str, main: String, change: &[&str], wanted: String| {
        let change = list(&OLD, change);
        cases.push(name, true, move |f| lists(f, &main, &change), move |f| settled(f, FAST, &[(LOOSENED, &wanted)]));
    };
    for (name, main, change, wanted) in [
        ("other lines", &[A][..], &[C, B][..], &[A, C, B][..]),
        ("the same line and others", &[A, B], &[A, C], &[A, B, C]),
        ("the same lines in another order", &[A, B], &[B, A, C], &[A, B, C]),
        ("two lines of one day about one check", &[A], &[A_AGAIN], &[A, A_AGAIN]),
    ] {
        taken(&format!("main and the change add {name}"), list(&OLD, main), change, list(&OLD, wanted));
    }
    let other = |new: &[&str]| list(&[REWORDED], new).replace("who agreed", "who agreed, and when");
    taken("the change adds a line, and main gives old ones other words and takes one away", other(&[A]), &[B], other(&[A, B]));
}

const WORDS: &str = "\nMore words.\n";

/// The change did something else than to add lines at the end, or main's table doesn't end there any more.
fn lines_that_do_not_fit(cases: &mut Merges) {
    let sentence = |text: &str, new: &str| list(&OLD, &[new]).replace("who agreed", text);
    for (name, main, change) in [
        ("both give one old line other words", list(&[FIRST, REWORDED], &[]), list(&[FIRST, OTHERWISE], &[])),
        ("both give one old line other words and add one", list(&[FIRST, REWORDED], &[A]), list(&[FIRST, OTHERWISE], &[B])),
        ("the change gives an old line other words, and both add one", list(&OLD, &[A]), list(&[FIRST, REWORDED], &[B])),
        ("both give the sentence above the list other words", sentence("who agreed, and when", ""), sentence("why and who agreed", "")),
        ("the change gives that sentence other words, and both add a line", list(&OLD, &[A]), sentence("why and who agreed", B)),
        ("both add a line, and the change puts another between old ones", list(&OLD, &[A]), list(&[FIRST, C, LAST], &[B])),
        ("both add a line, and the change adds words below it", list(&OLD, &[A]), list(&OLD, &[B, WORDS])),
        ("both add a line, and the change adds one that no reader sees in the table", list(&OLD, &[A]), list(&OLD, &[B, "\n", C])),
        ("both add a line, and main adds words below it", list(&OLD, &[A, WORDS]), list(&OLD, &[B])),
    ] {
        cases.conflict(name, &[LOOSENED], move |f| lists(f, &main, &change));
    }
    cases.conflict("both give one old line other words, and the change says that Git keeps both", &[LOOSENED], |f| {
        let [main, change] = [REWORDED, OTHERWISE].map(|last| list(&[FIRST, last], &[]));
        sides(f, [&[(LOOSENED, &list(&OLD, &[]))], &[(LOOSENED, &main)], &[(LOOSENED, &change), (".gitattributes", "*.md merge=union\n")]])
    });
}

fn not_the_list_alone(cases: &mut Merges) {
    cases.conflict("both add lines to the list and to another document", &[PAGE], |f| {
        f.write(LOOSENED, &list(&OLD, &[]))?;
        f.becomes_main()?;
        let step = |line: &'static str| {
            move |f: &Folder| {
                f.add(PAGE, line)?;
                f.add(LOOSENED, line)
            }
        };
        both(f, step(A), step(B))
    });
    // Both files are in conflict here, and one or both don't fit.
    let quill = with(&lock(), &[QUILL]);
    let quay = with(&lock(), &[QUAY]);
    let other = put(&quay, &[("\"1111", "\"5111")]);
    for (name, change, paths) in [
        ("both add an agreement and a crate, and the change gives an old line other words", quay, &[LOOSENED][..]),
        ("the same, and the change has another library too", other, &[LOOSENED, LOCK]),
    ] {
        let all = [lock(), quill.clone(), change];
        cases.conflict(name, paths, move |f| {
            f.write(LOOSENED, &list(&OLD, &[]))?;
            locks(f, &all, [&[(LOOSENED, &list(&OLD, &[A]))], &[(LOOSENED, &list(&[FIRST, REWORDED], &[B]))]])
        });
    }
}

/// `Cargo.lock` as Cargo writes it, which has two lines more than that of the other cases.
fn lock() -> String {
    format!("# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\n{LOCK_TEXT}")
}

/// The text with others at the places that hold these once.
fn put(text: &str, edits: &[(&str, &str)]) -> String {
    edits.iter().fold(
        text.to_string(),
        |text, (from, to)| {
            if text.matches(from).count() == 1 { text.replace(from, to) } else { panic!("Cargo.lock doesn't hold {from:?} once") }
        },
    )
}

/// A crate of ours and what it uses.
type Crate<'a> = (&'a str, &'a [&'a str]);

fn uses(names: &[&str]) -> String {
    names.iter().map(|name| format!(" \"{name}\",\n")).collect()
}

/// With these crates before `seed`, and `pump` uses each of them. So those of both sides meet at one place.
fn with(text: &str, crates: &[Crate]) -> String {
    const NEXT: &str = "[[package]]\nname = \"seed\"\n";
    let one = |(name, used): &Crate| format!("[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\ndependencies = [\n{}]\n\n", uses(used));
    let names: Vec<&str> = crates.iter().map(|one| one.0).collect();
    let text = put(text, &[(" \"pear\",\n", &format!(" \"pear\",\n{}", uses(&names)))]);
    text.replacen(NEXT, &(crates.iter().map(one).collect::<String>() + NEXT), 1)
}

/// With a newer `seed`, which `pump` uses.
fn newer(text: &str) -> String {
    put(
        text,
        &[
            ("name = \"seed\"\nversion = \"2.0.0\"", "name = \"seed\"\nversion = \"2.0.1\""),
            ("\"3333", "\"7333"),
            (" \"seed 2.0.0\",\n]", " \"seed 2.0.1\",\n]"),
        ],
    )
}

const FILE: &str = "crates/quay/src/lib.rs";
/// What each side has besides.
const CODES: [&[(&str, &str)]; 2] = [&[("crates/quill/src/lib.rs", "//! Of main.\n")], &[(FILE, "//! Of the change.\n")]];

/// `Cargo.lock` before, on main and in the change.
type Locks = [String; 3];

/// Git alone can't merge the two, or the case would be about something else.
fn locks(f: &Folder, [before, main, change]: &Locks, [of_main, of_change]: [&[(&str, &str)]; 2]) -> Planted {
    let main = [&[(LOCK, main.as_str())], of_main].concat();
    let change = [&[(LOCK, change.as_str())], of_change].concat();
    sides(f, [&[(LOCK, before)], &main, &change])?;
    f.commit()?;
    if f.git(&["merge-tree", "--write-tree", "main", "change"]).is_ok() { Err("Git merges this Cargo.lock by itself".into()) } else { Ok(()) }
}

/// What the change adds. Main adds `quill`, which stands behind it.
const QUAY: Crate = ("quay", &["fig", "seed 2.0.0"]);
const QUILL: Crate = ("quill", &["fig"]);

fn crates_of_both(cases: &mut Merges) {
    let mut taken = |name: &str, all: Locks, wanted: String| {
        cases.push(name, true, move |f| locks(f, &all, CODES), move |f| settled(f, PLAIN, &[(LOCK, &wanted)]));
    };
    let base = lock();
    let [quay, quill, both] = [&[QUAY][..], &[QUILL], &[QUAY, QUILL]].map(|crates| with(&base, crates));
    taken("both add a crate at one place", [base.clone(), quill.clone(), quay.clone()], both.clone());
    taken("the change removes a crate where main adds one", [quay, both, base.clone()], quill);

    let before = put(&base, &[(" \"fig\",\n", " \"conformance-register\",\n \"fig\",\n")]);
    let main = with(&newer(&before), &[QUILL]);
    let change = put(&base, &[(" \"seed 2.0.0\",\n", " \"seed 2.0.0\",\n \"xtask\",\n")]);
    let wanted = put(&with(&newer(&base), &[QUILL]), &[(" \"seed 2.0.1\",\n", " \"seed 2.0.1\",\n \"xtask\",\n")]);
    taken("both change what a crate uses, and main has a newer library", [before, main, change], wanted);
}

/// What two changes to the tests look like: both files are in conflict at once. Main has a newer library since.
fn tests_of_both(cases: &mut Merges) {
    const TESTS: &str = "conformance/quay/tests/quay.rs";
    const QUAY: Crate = ("quay", &["conformance-register"]);
    let change = |f: &Folder| {
        f.write(LOOSENED, &list(&OLD, &[]))?;
        let [one, other] = [&[A], &[B]].map(|new| list(&OLD, new));
        let all = [lock(), with(&newer(&lock()), &[QUILL]), with(&lock(), &[QUAY])];
        locks(f, &all, [&[(LOOSENED, &one)], &[(LOOSENED, &other), (TESTS, "//! Its tests.\n")]])
    };
    cases.refused_if(false, "both add an agreement and a crate, and that of the change is protected", &[TESTS], change);
    cases.push("the same with the technical director", true, change, |f| {
        settled(f, DIRECTED, &[(LOCK, &with(&newer(&lock()), &[QUAY, QUILL])), (LOOSENED, &list(&OLD, &[A, B]))])
    });
}

/// Only main may have other libraries than before.
fn other_libraries(cases: &mut Merges) {
    const FIG: &str = "[[package]]\nname = \"fig\"\nversion = \"0.3.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"5555555555555555555555555555555555555555555555555555555555555555\"\n\n";
    let mut refused = |name: &str, main: String, change: String| {
        let all = [lock(), main, change];
        cases.conflict(&format!("both add a crate, and {name}"), &[LOCK], move |f| locks(f, &all, CODES));
    };
    let (main, change) = (with(&lock(), &[QUILL]), with(&lock(), &[QUAY]));
    let valve = format!("{}\n[[package]]\nname = \"xtask\"", VALVE.trim_start());
    let edits: [(&str, &[(&str, &str)]); 3] = [
        ("a new library", &[("[[package]]\nname = \"xtask\"", &valve), (" \"fig\",\n \"seed 2.0.0\",\n", " \"fig\",\n \"seed 2.0.0\",\n \"valve\",\n")]),
        ("another checksum of a library", &[("\"1111", "\"5111")]),
        // As when a new crate switches on more of it.
        ("a library that uses more", &[(" \"seed 1.0.0\",\n", " \"fig\",\n \"seed 1.0.0\",\n")]),
    ];
    for (name, edits) in edits {
        refused(&format!("the change has {name}"), main.clone(), put(&change, edits));
    }
    let newest = newer(&with(&lock(), &[("quay", &["fig"])]));
    refused("the change has a newer library", main, newest);
    refused("that of the change uses a library that main has in another version by now", with(&newer(&lock()), &[QUILL]), change);
    let two = put(&lock(), &[(FIG, &format!("{FIG}{}", FIG.replace("0.3.0", "0.4.0").replace('5', "6"))), (" \"fig\",\n", " \"fig 0.3.0\",\n")]);
    let main = with(&two, &[("quill", &["fig 0.4.0"])]);
    refused("that of the change uses a library that main has in two versions by now", main, with(&lock(), &[("quay", &["fig"])]));
}

/// Cargo names a version only where there are two.
fn one_version_left(cases: &mut Merges) {
    const USES: &str = " \"fig\",\n \"pear\",\n \"seed 2.0.0\",\n";
    // Without `pear`, nothing uses the older `seed`.
    let one = |text: &str, new: &str| {
        let kept = |part: &&str| !part.starts_with("name = \"pear\"") && !part.starts_with("name = \"seed\"\nversion = \"1.0.0\"");
        put(&text.split("[[package]]\n").filter(kept).collect::<Vec<_>>().join("[[package]]\n"), &[(USES, new)])
    };
    let base = one(&lock(), " \"fig\",\n \"pear\",\n \"seed\",\n");
    let [main, wanted] = [&[QUILL][..], &[("quay", &["fig", "seed"]), QUILL]].map(|crates| with(&base, crates).replace(" \"pear\",\n", ""));
    let all = [lock(), main, with(&lock(), &[QUAY])];
    let ask = move |f: &Folder| settled_or_refused(f, PLAIN, LOCK, &wanted);
    let name = "both add a crate, and that of the change uses one of two versions, of which main has only that by now";
    cases.push(name, false, move |f| locks(f, &all, CODES), ask);
}

fn crates_that_do_not_fit(cases: &mut Merges) {
    const USER: Crate = ("quill", &["quay"]);
    let [none, old, other, used] = [&[][..], &[QUAY], &[("quay", &["fig"])], &[QUAY, USER]].map(|crates| with(&lock(), crates));
    for (name, main, change) in [
        ("main removes a crate that the change changes", &none, &other),
        ("the change removes a crate that main changes", &other, &none),
        ("main removes a crate that a new one of the change uses", &none, &used),
        ("the change removes a crate that a new one of main uses", &used, &none),
    ] {
        let all = [old.clone(), main.clone(), change.clone()];
        cases.conflict(name, &[LOCK], move |f| locks(f, &all, CODES));
    }
    // Whether the job drops one of the change, the words leave open. That of main would have to stay.
    let (main, both) = (with(&lock(), &[QUILL]), with(&lock(), &[QUAY, QUILL]));
    let remark = |text: &str| put(text, &[("[[package]]\nname = \"pump\"", "# Hello.\n[[package]]\nname = \"pump\"")]);
    let all = [lock(), main.clone(), remark(&old)];
    let ask = move |f: &Folder| settled_or_refused(f, PLAIN, LOCK, &both);
    cases.push("both add a crate, and the change has a remark in Cargo.lock", false, move |f| locks(f, &all, CODES), ask);
    let all = [lock(), remark(&main), old.clone()];
    cases.conflict("both add a crate, and main has a remark in Cargo.lock", &[LOCK], move |f| locks(f, &all, CODES));
    let all = [lock(), main, old];
    let same = all.clone();
    cases.conflict("both add a crate and change the same code", &[CODE], move |f| {
        locks(f, &same, [&[(CODE, "//! Of main.\n")], &[(CODE, "//! Of the change.\n")]])
    });
    cases.refused("both add a crate, and the change has a protected file beside code", &[ROWS, FILE], move |f| {
        locks(f, &all, [CODES[0], &[CODES[1][0], (ROWS, "# Of the change.\n")]])
    });
}
