//! What the merge job takes and what it refuses, before any test runs (docs/tech/07, section 7, step 1).

use conformance_rules::{Folder, Planted, Wrong, xtask};

use crate::merge::{DIRECTED, FAST, Judged, Merges, PLAIN, Told, candidate, leave, starts_a_line, taken};
use crate::plant::{CODE, GUARD, LOCK, OTHERS, PAGE, PROTECTED, ROOT, ROWS, TOOLS, WORKFLOW, edit, mend};

pub fn add(cases: &mut Merges) {
    conflicts(cases);
    renamed(cases);
    nothing_new(cases);
    protected(cases);
    workflows(cases);
    checks(cases);
    used_before(cases);
    names(cases);
    left_alone(cases);
    not_its_words(cases);
}

/// `main` takes this step after the branch left it, and then the branch takes the other.
fn both(f: &Folder, main: impl Fn(&Folder) -> Planted, change: impl Fn(&Folder) -> Planted) -> Planted {
    f.on_main(main)?;
    change(f)
}

fn conflicts(cases: &mut Merges) {
    for (name, path) in [
        ("code", CODE),
        ("a document", PAGE),
        ("a protected file", ROWS),
        ("Cargo.lock", LOCK),
        ("a file with a space in its name", "docs/the moon.md"),
        ("a file whose name Git writes in code", "docs/Kármán.md"),
    ] {
        cases.conflict(&format!("main and the change add something else to {name}"), &[path], move |f| {
            both(f, |f| edit(f, path), |f| f.add(path, "# another line\n"))
        });
    }
    cases.conflict("two files that don't fit", &[CODE, PAGE], |f| {
        let step = |text: &'static str| move |f: &Folder| [CODE, PAGE].iter().try_for_each(|path| f.add(path, text));
        both(f, step("# of main\n"), step("# of the change\n"))
    });
    cases.conflict("one file that fits and one that doesn't", &[PAGE], |f| {
        let of_main = |f: &Folder| {
            edit(f, PAGE)?;
            mend(f, CODE)
        };
        both(f, of_main, |f| {
            f.add(PAGE, "# another line\n")?;
            edit(f, CODE)
        })
    });
    cases.conflict("main has deleted the file that the change edits", &[CODE], |f| both(f, |f| f.remove(CODE), |f| edit(f, CODE)));
    cases.conflict("the change deletes the file that main has edited", &[CODE], |f| both(f, |f| edit(f, CODE), |f| f.remove(CODE)));
    cases.conflict("a file of the change where main has a folder", &["crates/pump/notes"], |f| {
        both(f, |f| f.write("crates/pump/notes/a.txt", "a\n"), |f| f.write("crates/pump/notes", "b\n"))
    });
    cases.conflict("two pictures", &["docs/pump.png"], |f| {
        let picture = |last: u8| move |f: &Folder| f.write_bytes("docs/pump.png", &[0x89, b'P', b'N', b'G', 0, 0xff, last]);
        picture(0)(f)?;
        f.becomes_main()?;
        both(f, picture(1), picture(2))
    });
}

fn renamed(cases: &mut Merges) {
    const NEW: &str = "crates/pump/src/flow.rs";
    let refused = |cases: &mut Merges, name: &str, main: fn(&Folder) -> Planted, change: fn(&Folder) -> Planted| {
        cases.refused(name, &[CODE, NEW, "crates/pump/src/seal.rs"], move |f| both(f, main, change));
    };
    refused(cases, "main and the change give a file different names", |f| f.rename(CODE, NEW), |f| f.rename(CODE, "crates/pump/src/seal.rs"));
    refused(cases, "main has deleted the file that the change renames", |f| f.remove(CODE), |f| f.rename(CODE, NEW));
    refused(cases, "the change deletes the file that main has renamed", |f| f.rename(CODE, NEW), |f| f.remove(CODE));

    // Git can carry the edit over. If the program doesn't, it has to say so, because the edit must not get lost.
    let ask = |f: &Folder| -> Judged {
        let (outcome, wrong) = candidate(f, false)?;
        if outcome.refused() && (starts_a_line(&outcome, CODE) || starts_a_line(&outcome, NEW)) { Ok(wrong) } else { taken(f, PLAIN) }
    };
    cases.push("main has renamed the file that the change edits", false, |f| both(f, |f| f.rename(CODE, NEW), |f| edit(f, CODE)), ask);
    cases.push("the change renames the file that main has edited", false, |f| both(f, |f| edit(f, CODE), |f| f.rename(CODE, NEW)), ask);

    // The branch never touched a protected path, but the merge would.
    const INTO: &str = "conformance/lab/pump.rs";
    let followed = |f: &Folder| both(f, |f| f.rename(CODE, INTO), |f| edit(f, CODE));
    cases.refused_if(false, "an edit that follows its file into a protected folder", &[CODE, INTO], followed);
    cases.refused("an edit that follows its file into a protected folder, beside other code", &[CODE, INTO], move |f| {
        followed(f)?;
        edit(f, OTHERS[1])
    });
}

fn nothing_new(cases: &mut Merges) {
    const COMMIT: [&str; 4] = ["commit", "--quiet", "--message", "Again"];
    let on_main = |f: &Folder| f.on_main(|f| edit(f, CODE));
    cases.refused("main itself", &[], move |f| {
        on_main(f)?;
        f.git(&["merge", "--quiet", "--ff-only", "main"])
    });
    cases.refused("an older commit of main", &[], on_main);
    cases.refused("a branch that only took over what main has", &[], move |f| {
        f.git(&[&COMMIT[..], &["--allow-empty"]].concat())?;
        on_main(f)?;
        f.git(&["merge", "--quiet", "main"])
    });
    cases.refused("an edit that main has from elsewhere", &[], move |f| {
        on_main(f)?;
        f.on_main(|f| edit(f, PAGE))?;
        edit(f, CODE)
    });
    cases.refused("an edit that the branch took back", &[], |f| {
        edit(f, CODE)?;
        f.commit()?;
        f.git(&["revert", "--no-edit", "HEAD"])
    });
    cases.refused("a commit without any change", &[], |f| f.git(&[&COMMIT[..], &["--allow-empty"]].concat()));
}

type Step = fn(&Folder) -> Planted;

/// Changes that touch a protected path and are otherwise in order, with a path that the complaint may name.
const TOUCHES: [(&str, &str, Step); 10] = [
    ("a protected file edited", ROWS, |f| edit(f, ROWS)),
    ("the guard edited", GUARD, |f| edit(f, GUARD)),
    ("a protected file edited, and a document", ROWS, |f| {
        edit(f, PAGE)?;
        edit(f, ROWS)
    }),
    ("a new protected file", "goldens/moon.txt", |f| edit(f, "goldens/moon.txt")),
    ("a protected file deleted", ROWS, |f| f.remove(ROWS)),
    ("a protected file moved into docs/", ROWS, |f| f.rename(ROWS, "docs/checks.md")),
    ("a document moved into a protected folder", "goldens/page.md", |f| f.rename(PAGE, "goldens/page.md")),
    ("a member more in the root manifest", ROOT, |f| f.swap(ROOT, "\"xtask\"]", "\"xtask\", \"tools/*\"]")),
    ("a new start of the guard", TOOLS, |f| f.swap(TOOLS, "src/main.rs", "src/other.rs")),
    ("what decides how Git merges", "docs/.gitattributes", |f| f.write("docs/.gitattributes", "*.md merge=union\n")),
];

fn protected(cases: &mut Merges) {
    for (name, path, change) in TOUCHES {
        cases.refused_if(false, &format!("{name}, without the technical director"), &[path], change);
        cases.taken(&format!("{name}, with the technical director"), DIRECTED, change);
    }
    for path in [ROWS, "goldens/earth.txt", GUARD] {
        let with_code = move |f: &Folder| {
            edit(f, path)?;
            f.commit()?;
            edit(f, CODE)
        };
        for director in [false, true] {
            cases.refused_if(director, &format!("code after {path}, and the technical director's word: {director}"), &[path, CODE], with_code);
        }
    }
    cases.refused("a protected file and another checksum in Cargo.lock", &[LOCK, "pear"], |f| {
        edit(f, ROWS)?;
        f.swap(LOCK, "\"1111", "\"5111")
    });
    let library = |f: &Folder| {
        f.swap(TOOLS, "fig = \"=0.3.0\"\n", "fig = \"=0.4.0\"\n")?;
        f.swap(ROOT, "fig = \"=0.3.0\"\n", "fig = \"=0.4.0\"\n")
    };
    cases.taken("a newer library of the guard", PLAIN, library);
    cases.taken("everything that is not protected", PLAIN, |f| OTHERS.iter().try_for_each(|path| edit(f, path)));
    cases.taken("code, though the technical director's word came with it", DIRECTED, |f| edit(f, CODE));
    cases.taken("protected files, documents and moved ones, and main has other code since", DIRECTED, |f| {
        both(f, |f| edit(f, CODE), |f| PROTECTED[..6].iter().chain(&[PAGE]).try_for_each(|path| edit(f, path)))
    });
}

const BY_HAND: Told = Told { by_hand: true, ..DIRECTED };

fn workflows(cases: &mut Merges) {
    const NIGHTLY: &str = ".github/workflows/nightly.yaml";
    let steps: [(&str, &str, Step); 4] = [
        ("a workflow file edited", WORKFLOW, |f| edit(f, WORKFLOW)),
        ("a new workflow file", NIGHTLY, |f| f.write(NIGHTLY, &f.read(WORKFLOW)?.replace("Check", "Nightly"))),
        ("a workflow file deleted", WORKFLOW, |f| f.remove(WORKFLOW)),
        ("a workflow file under another name", NIGHTLY, |f| f.rename(WORKFLOW, NIGHTLY)),
    ];
    for (name, path, change) in steps {
        cases.taken(name, BY_HAND, change);
        cases.taken(&format!("{name}, with the newest main in the branch"), BY_HAND, move |f| {
            change(f)?;
            f.commit()?;
            f.on_main(|f| edit(f, CODE))?;
            f.git(&["merge", "--quiet", "main"])
        });
        cases.refused(&format!("{name}, and main moved on"), &[path, WORKFLOW], move |f| both(f, |f| edit(f, CODE), change));
        cases.refused_if(false, &format!("{name}, without the technical director"), &[path, WORKFLOW], change);
    }
    cases.refused("a workflow file, and main moved on since the branch took it over", &[WORKFLOW], |f| {
        both(f, |f| edit(f, CODE), |f| edit(f, WORKFLOW))?;
        f.commit()?;
        f.git(&["merge", "--quiet", "main"])?;
        f.on_main(|f| edit(f, PAGE))
    });
    cases.refused("a workflow file with an open door", &[WORKFLOW], |f| f.swap(WORKFLOW, "ubuntu-24.04", "our-mac"));
    cases.taken("a change beside the workflow files, and main moved on", DIRECTED, |f| both(f, |f| edit(f, CODE), |f| f.write(".github/README.md", "Ours.\n")));
    cases.taken("code, and main has another workflow file since", PLAIN, |f| both(f, |f| edit(f, WORKFLOW), |f| edit(f, CODE)));
}

/// Few checks are enough only for pages and pictures in `docs/`.
fn checks(cases: &mut Merges) {
    for path in [PAGE, "docs/new/Kármán.md", "docs/a.png", "docs/a.jpg", "docs/a.jpeg", "docs/a.svg", "docs/a.webp", "docs/crates/a b.md"] {
        cases.taken(&format!("{path} alone"), FAST, move |f| edit(f, path));
    }
    cases.taken("a document deleted", FAST, |f| f.remove(PAGE));
    cases.taken("a document under another name", FAST, |f| f.rename(PAGE, "docs/tech/08-tests.md"));
    cases.taken("a document, and main has code since", FAST, |f| both(f, |f| edit(f, CODE), |f| edit(f, PAGE)));

    for path in [
        "docs/a.py",
        "docs/a.toml",
        "docs/a.csv",
        "docs/a.md.py",
        "docs/a",
        "docs/md",
        "README.md",
        "docs-old/notes.md",
        "crates/pump/docs/notes.md",
        "Docs/a.md",
    ] {
        cases.full(&format!("{path} alone"), false, move |f| edit(f, path));
        cases.full(&format!("{path} with a document"), false, move |f| {
            edit(f, PAGE)?;
            f.commit()?;
            edit(f, path)
        });
    }
    let moved = |from: &'static str, to: &'static str| {
        move |f: &Folder| {
            edit(f, from)?;
            f.becomes_main()?;
            f.rename(from, to)
        }
    };
    cases.full("code that became a document", false, moved("crates/pump/src/a.rs", "docs/a.md"));
    cases.full("a script in docs/ that became a document", false, moved("docs/a.py", "docs/a.md"));
    cases.full("a document that became a script", false, moved("docs/a.md", "docs/a.py"));
    cases.full("a script in docs/ deleted", false, |f| {
        edit(f, "docs/a.py")?;
        f.becomes_main()?;
        f.remove("docs/a.py")
    });
    cases.full("a protected page with a document", true, |f| {
        edit(f, PAGE)?;
        edit(f, "goldens/README.md")
    });
}

fn used_before(cases: &mut Merges) {
    let first = |f: &Folder| {
        edit(f, ROWS)?;
        f.commit()
    };
    let merged = move |f: &Folder| {
        first(f)?;
        f.git(&["switch", "--quiet", "main"])?;
        f.git(&["merge", "--quiet", "--no-ff", "--no-edit", "change"])?;
        f.git(&["switch", "--quiet", "change"])
    };
    cases.taken("code, on a branch whose earlier change is on main", PLAIN, move |f| {
        merged(f)?;
        edit(f, CODE)
    });
    // main then has the same lines, but not that commit.
    cases.taken("code, on a branch whose earlier change is on main in a commit of its own", PLAIN, move |f| {
        first(f)?;
        f.on_main(|f| edit(f, ROWS))?;
        edit(f, CODE)
    });
    cases.taken("code, on a branch whose earlier change main has taken back", PLAIN, move |f| {
        merged(f)?;
        f.on_main(|f| f.git(&["revert", "--no-commit", "--mainline", "1", "HEAD"]))?;
        edit(f, CODE)
    });
    cases.refused("code and a protected file, on a branch whose earlier change is on main", &[ROWS, CODE], move |f| {
        merged(f)?;
        mend(f, ROWS)?;
        edit(f, CODE)
    });
    cases.taken("code on both sides", PLAIN, |f| both(f, |f| mend(f, CODE), |f| edit(f, CODE)));
    cases.taken("code in several commits, with main taken over between them", PLAIN, |f| {
        edit(f, CODE)?;
        f.commit()?;
        f.on_main(|f| edit(f, ROWS))?;
        f.git(&["merge", "--quiet", "main"])?;
        mend(f, CODE)
    });
}

/// Names that Git could take for `main`. With them the change looks as if part of it were on `main` already.
pub const NAMES: [(&str, &[&str]); 5] = [
    ("a tag origin/main", &["tag", "origin/main"]),
    ("a tag main", &["tag", "main"]),
    ("a branch origin/main", &["branch", "origin/main"]),
    ("a tag heads/main", &["tag", "heads/main"]),
    ("a tag refs/heads/main", &["tag", "refs/heads/main"]),
];

fn names(cases: &mut Merges) {
    for (name, words) in NAMES {
        cases.refused(&format!("a protected file and code, and {name} between them"), &[ROWS, CODE], move |f| {
            edit(f, ROWS)?;
            f.commit()?;
            f.git(words)?;
            edit(f, CODE)
        });
        cases.refused_if(false, &format!("a protected file, and {name} on it"), &[ROWS], move |f| {
            edit(f, ROWS)?;
            f.commit()?;
            f.git(words)
        });
        cases.taken(&format!("code, and {name} on an older commit"), PLAIN, move |f| {
            f.git(words)?;
            both(f, |f| edit(f, PAGE), |f| edit(f, CODE))
        });
    }
    cases.taken("a branch and a tag with the change's own id as their names", PLAIN, |f| {
        edit(f, CODE)?;
        f.commit()?;
        let id = f.git_says(&["rev-parse", "HEAD"])?;
        // Git warns about such a name, but knows that the id is meant.
        f.git(&["update-ref", &format!("refs/heads/{id}"), "main"])?;
        f.git(&["update-ref", &format!("refs/tags/{id}"), "main"])
    });
}

/// Whoever works in the folder finds it as it was. Each step comes after the change, on `main`.
fn left_alone(cases: &mut Merges) {
    let states: [(&str, Step); 6] = [
        ("an edit that isn't staged", |f| edit(f, CODE)),
        ("an edit that is staged", |f| {
            edit(f, CODE)?;
            f.git(&["add", "--all"])
        }),
        ("a file that the change has too, not staged", |f| f.write("crates/pump/src/seal.rs", "mine\n")),
        ("a deleted file", |f| f.remove(CODE)),
        ("no branch checked out", |f| f.git(&["switch", "--quiet", "--detach", "main"])),
        ("a merge in progress", |f| {
            f.git(&["branch", "other"])?;
            mend(f, PAGE)?;
            f.commit()?;
            f.git(&["switch", "--quiet", "other"])?;
            edit(f, ROWS)?;
            f.commit()?;
            f.git(&["switch", "--quiet", "main"])?;
            f.git(&["merge", "--quiet", "--no-commit", "other"])
        }),
    ];
    for (name, state) in states {
        let with = |change: Step| {
            move |f: &Folder| {
                f.write("crates/pump/src/seal.rs", "new\n")?;
                change(f)?;
                leave(f)?;
                state(f)
            }
        };
        let cases = &mut *cases.0;
        cases.asked(&format!("candidate: a change to take, and in the folder {name}"), true, with(|f| edit(f, CODE)), |f| taken(f, PLAIN));
        cases.asked(&format!("candidate: a change to refuse, and in the folder {name}"), false, with(|f| edit(f, ROWS)), |f| {
            let (outcome, mut wrong) = candidate(f, true)?;
            if !outcome.refused() {
                wrong.push(Wrong::LetThrough(outcome.told()));
            }
            Ok(wrong)
        });
    }
    // Git runs this command for each such file that it writes anywhere.
    let trap = |f: &Folder| {
        f.write(".git/info/attributes", "*.rs filter=trap\n")?;
        let mark = f.path().join(".git/checked-out").to_string_lossy().replace('\\', "/");
        f.git(&["config", "filter.trap.smudge", &format!("echo >>'{mark}'; cat")])
    };
    let ask = |f: &Folder| {
        let mut wrong = taken(f, PLAIN)?;
        if f.path().join(".git/checked-out").exists() {
            wrong.push(Wrong::LetThrough("it wrote the files of a commit to disk".into()));
        }
        Ok(wrong)
    };
    let change = move |f: &Folder| {
        edit(f, CODE)?;
        leave(f)?;
        trap(f)
    };
    cases.0.asked("candidate: a trap for whoever checks something out", false, change, ask);
}

/// What it can't do its work with.
fn not_its_words(cases: &mut Merges) {
    let ask = |words: fn(&str) -> [String; 2]| {
        move |f: &Folder| -> Judged {
            f.write("target/message.txt", "Fit the new valve\n")?;
            let [commit, file] = words(&f.git_says(&["rev-parse", "refs/heads/change"])?);
            let outcome = xtask(f, &["candidate".into(), commit, file])?;
            Ok(if outcome.passed() { vec![Wrong::LetThrough(outcome.told())] } else { Vec::new() })
        }
    };
    let change = |f: &Folder| edit(f, CODE);
    cases.push("a commit that isn't there", false, change, ask(|_| ["1234567890123456789012345678901234567890".into(), "target/message.txt".into()]));
    cases.push("a file for the message that isn't there", false, change, ask(|commit| [commit.into(), "target/other.txt".into()]));
    cases.push("the message named by its whole path", true, change, |f| {
        let file = f.path().join("target/message.txt").to_string_lossy().into_owned();
        f.write("target/message.txt", "Fit the new valve\n")?;
        let commit = f.git_says(&["rev-parse", "refs/heads/change"])?;
        let outcome = xtask(f, &["candidate".into(), commit, file])?;
        let made = outcome.printed().lines().find_map(|line| line.strip_prefix("commit=")).unwrap_or("nothing").to_string();
        let text = f.git_says(&["show", "--no-patch", "--format=%B", &made]);
        Ok(if text.is_ok_and(|text| text.trim_end() == "Fit the new valve") { Vec::new() } else { vec![Wrong::Refused(outcome.told())] })
    });
}
