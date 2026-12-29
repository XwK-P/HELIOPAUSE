//! The nightly list: every commit on `main` that touched a protected path, the newest first, each with its day, the start of
//! its id, its title and, indented below it, every protected path. What a branch did in several commits counts as the one
//! that brought it to `main`.

use std::collections::BTreeMap;

use conformance_rules::{Cases, Folder, Planted, Wrong, xtask};

use crate::candidate::NAMES;
use crate::plant::{CODE, GUARD, LOCK, PAGE, ROOT, ROOT_TEXT, ROWS, TOOLS, TOOLS_TEXT, edit, mend, text_of};

/// A commit that the list has to name, by its title, with its day and its protected paths. Of a title with "…" only the start is known.
type Entry = (&'static str, &'static str, &'static [&'static str]);

/// The start of every history here. Its commit with the title below brought the guard.
const START: Entry = ("Bring the guard", "2026-03-02", &[ROWS, GUARD, "goldens/earth.txt"]);
/// Whether a manifest that is new counts as touched, the documents don't say.
const UNSAID: [&str; 2] = [ROOT, TOOLS];

pub fn repository() -> Result<Folder, String> {
    let f = Folder::new();
    f.git(&["init", "--quiet", "--initial-branch=main", "--template="])?;
    for path in [CODE, PAGE, "README.md", "crates/pump/checks.toml"] {
        f.write(path, &text_of(path))?;
    }
    commit(&f, 1, "Start with a page")?;
    for path in START.2 {
        f.write(path, &text_of(path))?;
    }
    f.write(ROOT, ROOT_TEXT)?;
    f.write(TOOLS, TOOLS_TEXT)?;
    commit(&f, 2, START.0)?;
    f.git(&["branch", "change"])?;
    Ok(f)
}

/// Commits everything there is at noon of this day in March, so that the day is the same everywhere.
fn commit(f: &Folder, day: u32, title: &str) -> Planted {
    f.git(&["add", "--all"])?;
    on(f, day, &["commit", "--quiet", "--allow-empty-message", "--message", title])
}

fn on(f: &Folder, day: u32, words: &[&str]) -> Planted {
    let date = format!("2026-03-{day:02}T12:00:00Z");
    f.git_with(&[("GIT_AUTHOR_DATE", &date), ("GIT_COMMITTER_DATE", &date)], words).map(|_| ())
}

fn merge(f: &Folder, day: u32, words: &[&str]) -> Planted {
    on(f, day, &[&["merge", "--quiet", "--no-ff"], words].concat())
}

/// The list names these besides the start, the newest first, and nothing else.
fn lists(cases: &mut Cases, name: &str, wanted: &'static [Entry], history: impl Fn(&Folder) -> Planted + Send + 'static) {
    let all: Vec<Entry> = wanted.iter().chain(&[START]).copied().collect();
    listed(cases, name, wanted.is_empty(), all, history);
}

fn listed(cases: &mut Cases, name: &str, honest: bool, wanted: Vec<Entry>, history: impl Fn(&Folder) -> Planted + Send + 'static) {
    cases.asked(&format!("touched: {name}"), honest, history, move |f| {
        let outcome = xtask(f, &["touched".into()])?;
        if !outcome.passed() {
            return Ok(wanted.iter().map(|entry| Wrong::LetThrough(format!("{} isn't listed\n{}", entry.0, outcome.told()))).collect());
        }
        let log = f.git_says(&["log", "--all", "--format=%H %s"])?;
        let titles: BTreeMap<&str, &str> = log.lines().filter_map(|line| line.split_once(' ')).collect();
        let named = read(outcome.printed(), &titles);
        Ok(compare(&named, &wanted).into_iter().map(|wrong| wrong.with(outcome.printed())).collect())
    });
}

/// What the list says of one commit.
struct Named<'a> {
    title: &'a str,
    line: &'a str,
    paths: Vec<&'a str>,
}

/// Reads a line that isn't indented and holds the start of an id. The day stands before it, and the title after it, which may
/// hold other ids.
fn read<'a>(list: &'a str, titles: &BTreeMap<&str, &'a str>) -> Vec<Named<'a>> {
    let mut all: Vec<Named> = Vec::new();
    for line in list.lines().filter(|line| !line.trim().is_empty()) {
        if line.starts_with(char::is_whitespace) {
            if let Some(last) = all.last_mut() {
                last.paths.push(line.trim());
            }
            continue;
        }
        // not a limit: Git shows at least 7 digits of an id, so a shorter word is something else
        let mut words = line.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| word.get(..7).is_some());
        let title = words.find_map(|word| titles.iter().find(|(id, _)| id.starts_with(word))).map(|(_, title)| *title);
        all.extend(title.map(|title| Named { title, line, paths: Vec::new() }));
    }
    all
}

enum Slip {
    LeftOut(String),
    Added(String),
}

impl Slip {
    fn with(self, list: &str) -> Wrong {
        match self {
            Slip::LeftOut(what) => Wrong::LetThrough(format!("{what} isn't listed\n{list}")),
            Slip::Added(what) => Wrong::Refused(format!("{what}\n{list}")),
        }
    }
}

impl Named<'_> {
    fn is(&self, title: &str) -> bool {
        title.strip_suffix('…').map_or(self.title == title, |start| self.title.starts_with(start))
    }
}

fn compare(named: &[Named], wanted: &[Entry]) -> Vec<Slip> {
    let mut all = Vec::new();
    for (title, day, paths) in wanted {
        let Some(entry) = named.iter().find(|entry| entry.is(title)) else {
            all.push(Slip::LeftOut((*title).into()));
            continue;
        };
        for path in paths.iter().filter(|path| !entry.paths.contains(path)) {
            all.push(Slip::LeftOut(format!("{path} of {title}")));
        }
        for path in entry.paths.iter().filter(|path| !paths.contains(path) && !UNSAID.contains(path)) {
            all.push(Slip::Added(format!("{path} of {title} isn't protected or didn't change")));
        }
        if !entry.line.contains(day) || !entry.line.contains(entry.title) {
            all.push(Slip::Added(format!("the line of {title} lacks its day {day} or its title")));
        }
    }
    let order: Vec<&str> = wanted.iter().map(|entry| entry.0).filter(|title| named.iter().any(|entry| entry.is(title))).collect();
    let listed: Vec<&str> = named.iter().map(|entry| entry.title).collect();
    if !(order.len() == listed.len() && named.iter().zip(&order).all(|(entry, title)| entry.is(title))) {
        all.push(Slip::Added(format!("the commits should be {order:?} and are {listed:?}")));
    }
    all
}

pub fn add(cases: &mut Cases) {
    steps(cases);
    kinds(cases);
    odd_names(cases);
    lookalikes(cases);
    branches(cases);
    more_branches(cases);
    undone(cases);
    manifests(cases);
    no_plain_file(cases);
    titles(cases);
    beginnings(cases);
    which_main(cases);
    without_history(cases);
}

fn steps(cases: &mut Cases) {
    lists(cases, "nothing but the start", &[], |_| Ok(()));
    lists(cases, "commits of code and documents", &[], |f| {
        edit(f, CODE)?;
        commit(f, 3, "Mend the pump")?;
        edit(f, PAGE)?;
        commit(f, 4, "Write a page")
    });
    lists(cases, "a protected file between two commits of code", &[("Test it", "2026-03-04", &[ROWS])], |f| {
        edit(f, CODE)?;
        commit(f, 3, "Mend the pump")?;
        edit(f, ROWS)?;
        edit(f, PAGE)?;
        commit(f, 4, "Test it")?;
        edit(f, CODE)?;
        commit(f, 5, "Mend it again")
    });
    lists(
        cases,
        "three commits, one of them with code too",
        &[("Third", "2026-03-05", &[ROWS]), ("Second", "2026-03-04", &[GUARD]), ("First", "2026-03-03", &[ROWS, "goldens/earth.txt"])],
        |f| {
            edit(f, ROWS)?;
            edit(f, "goldens/earth.txt")?;
            commit(f, 3, "First")?;
            edit(f, GUARD)?;
            edit(f, CODE)?;
            commit(f, 4, "Second")?;
            edit(f, ROWS)?;
            commit(f, 5, "Third")
        },
    );
    lists(cases, "an edit and its undoing", &[("Not so", "2026-03-04", &[ROWS]), ("Test it", "2026-03-03", &[ROWS])], |f| {
        edit(f, ROWS)?;
        commit(f, 3, "Test it")?;
        f.git(&["revert", "--no-commit", "HEAD"])?;
        commit(f, 4, "Not so")
    });
    lists(cases, "a commit without a change", &[], |f| on(f, 3, &["commit", "--quiet", "--allow-empty", "--message", "Nothing"]));
}

/// Everything that counts as touching a protected path.
fn kinds(cases: &mut Cases) {
    const MOVED: &str = "conformance/register/pump/checks.toml";
    const OPEN: &str = "crates/pump/checks.toml";
    lists(cases, "a file moved out of a protected folder", &[("Move", "2026-03-03", &[ROWS])], |f| {
        f.rename(ROWS, "crates/pump/rows.toml")?;
        commit(f, 3, "Move")
    });
    lists(cases, "a file moved into a protected folder", &[("Move", "2026-03-03", &[MOVED])], |f| {
        f.rename(OPEN, MOVED)?;
        commit(f, 3, "Move")
    });
    lists(cases, "a file moved from one protected folder to another", &[("Move", "2026-03-03", &[ROWS, "oracles/checks.toml"])], |f| {
        f.rename(ROWS, "oracles/checks.toml")?;
        commit(f, 3, "Move")
    });
    lists(cases, "a protected file deleted", &[("Delete", "2026-03-03", &[ROWS])], |f| {
        f.remove(ROWS)?;
        commit(f, 3, "Delete")
    });
    lists(cases, "a protected file that may be started now", &[("Start it", "2026-03-03", &[GUARD])], |f| {
        f.git(&["update-index", "--chmod=+x", GUARD])?;
        on(f, 3, &["commit", "--quiet", "--message", "Start it"])?;
        f.git(&["reset", "--quiet", "--hard"])
    });
    lists(cases, "a link in the place of a protected folder", &[("Link", "2026-03-03", &["oracles"])], |f| {
        f.link("oracles", "crates/pump")?;
        commit(f, 3, "Link")
    });
    lists(cases, "a link above a protected folder", &[("Link", "2026-03-03", &["packs"])], |f| {
        f.link("packs", "crates/pump")?;
        commit(f, 3, "Link")
    });
    const ANYWHERE: [&str; 5] =
        [".gitattributes", "crates/pump/.cargo/config.toml", "crates/pump/rust-toolchain", "docs/.gitattributes", "rust-toolchain.toml"];
    lists(cases, "what decides what Cargo and Git do, in any folder", &[("Decide", "2026-03-03", &ANYWHERE)], |f| {
        ANYWHERE.iter().try_for_each(|path| edit(f, path))?;
        commit(f, 3, "Decide")
    });
    const EACH: [&str; 8] = [
        ".config/nextest.toml",
        ".github/CODEOWNERS",
        "baselines/swing.toml",
        "clippy.toml",
        "conformance/lab/tests/lab.rs",
        "oracles/planets.toml",
        "packs/base/scenarios/swing.toml",
        "xtask/README.md",
    ];
    lists(cases, "one file in each protected place", &[("All of them", "2026-03-03", &EACH)], |f| {
        EACH.iter().try_for_each(|path| edit(f, path))?;
        commit(f, 3, "All of them")
    });
}

/// Some systems can't hold the capitals, so the others stand alone too.
fn odd_names(cases: &mut Cases) {
    const ODD: [&str; 3] = ["Goldens/moon.txt", "goldens/Kármán.txt", "goldens/the moon.txt"];
    lists(cases, "names with capitals, accents and a space", &[("Names", "2026-03-03", &ODD)], |f| {
        ODD.iter().try_for_each(|path| edit(f, path))?;
        commit(f, 3, "Names")
    });
    const EVERYWHERE: [&str; 2] = [ODD[1], ODD[2]];
    lists(cases, "names with accents and a space", &[("Names", "2026-03-03", &EVERYWHERE)], |f| {
        EVERYWHERE.iter().try_for_each(|path| edit(f, path))?;
        commit(f, 3, "Names")
    });
}

fn lookalikes(cases: &mut Cases) {
    lists(cases, "names that only look protected", &[], |f| {
        for path in ["conformance.md", "goldens-old/a.txt", "packs/base/scenarios.toml", "crates/xtask-old/a.rs", "docs/goldens/a.md", LOCK] {
            edit(f, path)?;
        }
        commit(f, 3, "Look alike")
    });
    lists(cases, "what a library of others brings along", &[], |f| {
        for path in ["third_party/pear/.cargo/config.toml", "third_party/pear/rust-toolchain.toml", "third_party/pear/.gitattributes"] {
            edit(f, path)?;
        }
        commit(f, 3, "Bring a library")
    });
    lists(cases, "a protected file that isn't committed", &[], |f| {
        edit(f, ROWS)?;
        f.git(&["add", "--all"])?;
        edit(f, GUARD)
    });
}

/// Three commits of a branch, two of them with protected files.
fn work(f: &Folder) -> Planted {
    f.git(&["switch", "--quiet", "change"])?;
    edit(f, ROWS)?;
    commit(f, 3, "Work, part one")?;
    edit(f, PAGE)?;
    commit(f, 4, "Work, part two")?;
    edit(f, "goldens/earth.txt")?;
    commit(f, 5, "Work, part three")?;
    f.git(&["switch", "--quiet", "main"])
}

fn branches(cases: &mut Cases) {
    const BOTH: Entry = ("Merge the work", "2026-03-08", &[ROWS, "goldens/earth.txt"]);
    lists(cases, "a branch of three commits", &[BOTH], |f| {
        work(f)?;
        merge(f, 8, &["--message", BOTH.0, "change"])
    });
    lists(cases, "a branch of three commits, and main moved on", &[BOTH, ("Meanwhile", "2026-03-06", &[GUARD])], |f| {
        work(f)?;
        edit(f, GUARD)?;
        commit(f, 6, "Meanwhile")?;
        merge(f, 8, &["--message", BOTH.0, "change"])
    });
    lists(cases, "a branch of three commits, and code after it", &[BOTH], |f| {
        work(f)?;
        merge(f, 8, &["--message", BOTH.0, "change"])?;
        edit(f, CODE)?;
        commit(f, 9, "Mend the pump")
    });
    lists(cases, "a branch of code, and main moved on with a protected file", &[("Meanwhile", "2026-03-06", &[GUARD])], |f| {
        f.git(&["switch", "--quiet", "change"])?;
        edit(f, CODE)?;
        commit(f, 3, "Mend the pump")?;
        f.git(&["switch", "--quiet", "main"])?;
        edit(f, GUARD)?;
        commit(f, 6, "Meanwhile")?;
        merge(f, 8, &["--message", "Merge the pump", "change"])
    });
    // Seen from the branch the merge brings a protected file. Seen from main it doesn't.
    lists(cases, "a branch of code that took over a protected file from main", &[("Meanwhile", "2026-03-04", &[GUARD])], |f| {
        edit(f, GUARD)?;
        commit(f, 4, "Meanwhile")?;
        f.git(&["switch", "--quiet", "change"])?;
        edit(f, CODE)?;
        commit(f, 5, "Mend the pump")?;
        merge(f, 6, &["--message", "Take over main", "main"])?;
        f.git(&["switch", "--quiet", "main"])?;
        merge(f, 8, &["--message", "Merge the pump", "change"])
    });
}

fn undone(cases: &mut Cases) {
    // Nothing of it changed main.
    lists(cases, "a branch that changed a protected file and changed it back", &[], |f| {
        f.git(&["switch", "--quiet", "change"])?;
        edit(f, ROWS)?;
        commit(f, 3, "Try it")?;
        f.git(&["revert", "--no-commit", "HEAD"])?;
        edit(f, CODE)?;
        commit(f, 4, "Do without")?;
        f.git(&["switch", "--quiet", "main"])?;
        merge(f, 8, &["--message", "Merge the pump", "change"])
    });
}

fn more_branches(cases: &mut Cases) {
    let two = |f: &Folder, first: &str, second: &str| {
        for (branch, day, path) in [("one", 3, first), ("two", 4, second)] {
            f.git(&["switch", "--quiet", "--create", branch, "change"])?;
            edit(f, path)?;
            commit(f, day, branch)?;
        }
        f.git(&["switch", "--quiet", "main"])
    };
    lists(cases, "two branches brought by one commit", &[("Merge both", "2026-03-08", &[ROWS, GUARD])], move |f| {
        two(f, ROWS, GUARD)?;
        merge(f, 8, &["--message", "Merge both", "one", "two"])
    });
    lists(cases, "two branches, each with a merge of its own", &[("Merge two", "2026-03-08", &[GUARD]), ("Merge one", "2026-03-07", &[ROWS])], move |f| {
        two(f, ROWS, GUARD)?;
        merge(f, 7, &["--message", "Merge one", "one"])?;
        merge(f, 8, &["--message", "Merge two", "two"])
    });
    lists(cases, "a branch that a branch had taken in", &[("Merge one", "2026-03-08", &[GUARD])], move |f| {
        two(f, CODE, GUARD)?;
        f.git(&["switch", "--quiet", "one"])?;
        merge(f, 6, &["--message", "Take in two", "two"])?;
        f.git(&["switch", "--quiet", "main"])?;
        merge(f, 8, &["--message", "Merge one", "one"])
    });
    lists(cases, "a protected file that only the merge itself changed", &[("Merge the pump", "2026-03-08", &[ROWS])], move |f| {
        two(f, CODE, PAGE)?;
        merge(f, 7, &["--no-commit", "one"])?;
        mend(f, ROWS)?;
        commit(f, 8, "Merge the pump")
    });
}

/// Of these two files only a part is protected.
fn manifests(cases: &mut Cases) {
    let open: [(&str, &str, &str, &str); 3] = [
        ("a newer library of the project", ROOT, "fig = \"=0.3.0\"", "fig = \"=0.4.0\""),
        ("another profile", ROOT, "opt-level = 1", "opt-level = 2"),
        ("a newer library of the guard", TOOLS, "fig = \"=0.3.0\"", "fig = \"=0.4.0\""),
    ];
    for (name, path, from, to) in open {
        lists(cases, name, &[], move |f| {
            f.swap(path, from, to)?;
            commit(f, 3, "Change a manifest")
        });
    }
    const IN_ROOT: &[Entry] = &[("Change a manifest", "2026-03-03", &[ROOT])];
    const IN_TOOLS: &[Entry] = &[("Change a manifest", "2026-03-03", &[TOOLS])];
    // The commit that starts the history may name them or not, but here they must stand.
    for (name, wanted, path, from, to) in [
        ("another member", IN_ROOT, ROOT, "\"xtask\"]", "\"xtask\", \"tools/*\"]"),
        ("a [patch]", IN_ROOT, ROOT, "[profile.dev]", "[patch.crates-io]\nfig = { path = \"third_party/fig\" }\n\n[profile.dev]"),
        ("another register", IN_ROOT, ROOT, "path = \"conformance/register\"", "path = \"third_party/register\""),
        (
            "a member and a newer library",
            IN_ROOT,
            ROOT,
            "\"xtask\"]\nexclude = [\"crates/old\"]\n\n[workspace.dependencies]\nfig = \"=0.3.0\"",
            "\"xtask\"]\n\n[workspace.dependencies]\nfig = \"=0.4.0\"",
        ),
        ("another start of the guard", IN_TOOLS, TOOLS, "src/main.rs", "src/other.rs"),
        ("a guard without the register", IN_TOOLS, TOOLS, "conformance-register.workspace = true\n", ""),
    ] {
        lists(cases, name, wanted, move |f| {
            f.swap(path, from, to)?;
            commit(f, 3, "Change a manifest")
        });
    }
    let by_branch = |from: &'static str, to: &'static str| {
        move |f: &Folder| {
            f.git(&["switch", "--quiet", "change"])?;
            f.swap(ROOT, from, to)?;
            commit(f, 3, "Change a manifest")?;
            f.git(&["switch", "--quiet", "main"])?;
            merge(f, 8, &["--message", "Merge a manifest", "change"])
        }
    };
    lists(cases, "a branch with another member", &[("Merge a manifest", "2026-03-08", &[ROOT])], by_branch("[\"crates/old\"]", "[\"crates/pump\"]"));
    lists(cases, "a branch with a newer library", &[], by_branch("fig = \"=0.3.0\"", "fig = \"=0.4.0\""));
}

/// These two are open for the most part, but only as plain files.
fn no_plain_file(cases: &mut Cases) {
    const IN_ROOT: &[Entry] = &[("Change what it is", "2026-03-04", &[ROOT])];
    const IN_LOCK: &[Entry] = &[("Change what it is", "2026-03-04", &[LOCK])];
    for (path, wanted) in [(ROOT, IN_ROOT), (LOCK, IN_LOCK)] {
        let locked = |f: &Folder| {
            f.write(LOCK, "version = 4\n")?;
            commit(f, 3, "Lock the libraries")
        };
        lists(cases, &format!("a link in the place of {path}"), wanted, move |f| {
            locked(f)?;
            f.write("crates/pump/kept.toml", &f.read(path)?)?;
            f.link(path, "crates/pump/kept.toml")?;
            commit(f, 4, wanted[0].0)
        });
        lists(cases, &format!("{path} as a program"), wanted, move |f| {
            locked(f)?;
            f.git(&["update-index", "--chmod=+x", path])?;
            on(f, 4, &["commit", "--quiet", "--message", wanted[0].0])?;
            f.git(&["reset", "--quiet", "--hard"])
        });
    }
}

fn titles(cases: &mut Cases) {
    const TITLES: [&[Entry]; 8] = [
        &[("Say \"yes\" and 'no'", "2026-03-03", &[ROWS])],
        &[("%h %s %n 100%", "2026-03-03", &[ROWS])],
        &[("--oneline", "2026-03-03", &[ROWS])],
        &[("Kármán’s line – 100 km ☄", "2026-03-03", &[ROWS])],
        &[("A | B \\ C $HOME `id` <b>", "2026-03-03", &[ROWS])],
        &[("2026-01-01 0123456789 An older one", "2026-03-03", &[ROWS])],
        &[("conformance/lab/tests/lab.rs", "2026-03-03", &[ROWS])],
        &[(
            "One, two, three, four, five, six, seven, eight, nine, ten, eleven, twelve, thirteen, fourteen, fifteen, sixteen, seventeen",
            "2026-03-03",
            &[ROWS],
        )],
    ];
    for wanted in TITLES {
        let title = wanted[0].0;
        lists(cases, &format!("the title {title:?}"), wanted, move |f| {
            edit(f, ROWS)?;
            commit(f, 3, title)
        });
    }
    lists(cases, "a title that names another commit", &[("Take back …", "2026-03-04", &[ROWS])], |f| {
        edit(f, CODE)?;
        commit(f, 3, "Mend the pump")?;
        let id = f.git_says(&["rev-parse", "HEAD"])?;
        edit(f, ROWS)?;
        commit(f, 4, &format!("Take back {id}"))
    });
    lists(cases, "a commit whose message has more lines", &[("Test it", "2026-03-03", &[ROWS])], |f| {
        edit(f, ROWS)?;
        commit(f, 3, "Test it\n\n2026-03-02 1234567 Not a title\n    goldens/moon.txt\n")
    });
    lists(cases, "a commit without a title", &[("", "2026-03-03", &[ROWS])], |f| {
        edit(f, ROWS)?;
        commit(f, 3, "")
    });
}

/// Puts another history on `main`, which starts with this.
fn start_again(f: &Folder, first: impl Fn(&Folder) -> Planted) -> Planted {
    f.git(&["switch", "--quiet", "--orphan", "again"])?;
    first(f)?;
    f.git(&["branch", "--force", "main"])?;
    f.git(&["switch", "--quiet", "main"])
}

fn beginnings(cases: &mut Cases) {
    let with_everything = |f: &Folder| {
        for path in [ROWS, GUARD, CODE] {
            edit(f, path)?;
        }
        commit(f, 3, "Everything")
    };
    listed(cases, "a first commit with protected files", false, vec![("Everything", "2026-03-03", &[ROWS, GUARD])], move |f| start_again(f, with_everything));
    listed(cases, "a first commit with nothing protected", true, Vec::new(), |f| {
        start_again(f, |f| {
            edit(f, CODE)?;
            commit(f, 3, "Code")
        })
    });
    let before: Vec<Entry> = vec![("Bring it", "2026-03-04", &[GUARD]), ("Rows", "2026-03-03", &[ROWS])];
    listed(cases, "a protected file from before there was a guard", false, before, |f| {
        start_again(f, |f| {
            edit(f, ROWS)?;
            commit(f, 3, "Rows")?;
            edit(f, GUARD)?;
            commit(f, 4, "Bring it")
        })
    });
    const FIRST: &[Entry] = &[("The first of many", "2026-03-03", &[ROWS])];
    lists(cases, "a protected file, and 300 commits after it", FIRST, |f| {
        edit(f, ROWS)?;
        commit(f, 3, FIRST[0].0)?;
        let mut parent = f.git_says(&["rev-parse", "HEAD"])?;
        let tree = f.git_says(&["rev-parse", "HEAD^{tree}"])?;
        for step in 1..=300 {
            parent = f.git_says(&["commit-tree", "-p", &parent, "-m", &format!("Step {step}"), &tree])?;
        }
        f.git(&["reset", "--quiet", "--hard", &parent])
    });
}

/// `main` is the branch, of the server if the folder knows it, and nothing else that has its name.
fn which_main(cases: &mut Cases) {
    const AHEAD: &[Entry] = &[("Ahead", "2026-03-04", &[GUARD])];
    let ahead = |f: &Folder| {
        f.git(&["switch", "--quiet", "change"])?;
        edit(f, GUARD)?;
        commit(f, 4, "Ahead")
    };
    lists(cases, "main of the server is ahead", AHEAD, move |f| {
        ahead(f)?;
        f.git(&["switch", "--quiet", "main"])?;
        f.git(&["update-ref", "refs/remotes/origin/main", "change"])
    });
    lists(cases, "main isn't checked out, and the branch that is has more", &[], ahead);
    for (name, words) in NAMES {
        lists(cases, &format!("{name} on a commit that main doesn't have"), &[], move |f| {
            ahead(f)?;
            f.git(words)?;
            f.git(&["switch", "--quiet", "main"])
        });
        lists(cases, &format!("{name} on an older commit"), &[("Ahead", "2026-03-04", &[GUARD])], move |f| {
            f.git(words)?;
            edit(f, GUARD)?;
            commit(f, 4, "Ahead")
        });
    }
}

/// Where the history was cut off, a commit would seem to bring every file, and those before it would be missing.
fn without_history(cases: &mut Cases) {
    for depth in ["1", "2"] {
        let history = |f: &Folder| {
            edit(f, CODE)?;
            commit(f, 3, "Mend the pump")
        };
        cases.asked(&format!("touched: a copy with only the last {depth} commits"), false, history, move |f| {
            let copy = Folder::new();
            let from = format!("file://{}", f.path().to_string_lossy().replace('\\', "/"));
            copy.git(&["clone", "--quiet", "--depth", depth, "--branch", "main", &from, "."])?;
            let outcome = xtask(&copy, &["touched".into()])?;
            Ok(if outcome.passed() { vec![Wrong::LetThrough(outcome.told())] } else { Vec::new() })
        });
    }
}
