//! A workflow file goes in like any other protected one, also when `main` has moved on. Only what Git puts together from two
//! versions of it may not, because GitHub takes such a file from the job only if a branch has the very same one (docs/tech/07,
//! section 7, step 1).

use conformance_rules::{Folder, Planted};

use crate::candidate::{Step, both};
use crate::merge::{DIRECTED, FAST, Judged, Merges, PLAIN, candidate, unless};
use crate::plant::{CODE, OTHERS, PAGE, WORKFLOW, WORKFLOW_TEXT, edit, mend, text_of};

const NIGHTLY: &str = ".github/workflows/nightly.yaml";

pub fn add(cases: &mut Merges) {
    one_side(cases);
    put_together(cases);
    followed(cases);
    no_way_together(cases);
    side_by_side(cases);
    same_on_both(cases);
    undone(cases);
    taken_back(cases);
    taken_back_by_merges(cases);
}

fn nightly(f: &Folder) -> Planted {
    f.write(NIGHTLY, &WORKFLOW_TEXT.replace("Check", "Nightly"))
}

/// Two edits far enough apart that Git can merge them.
fn top(f: &Folder) -> Planted {
    f.swap(WORKFLOW, "name: Check\n", "name: Check it all\n")
}

fn end(f: &Folder) -> Planted {
    edit(f, WORKFLOW)
}

fn merge_main(f: &Folder) -> Planted {
    f.commit()?;
    f.git(&["merge", "--quiet", "--no-edit", "main"])
}

/// Each in order once the technical director agrees, with the path that the complaint may name.
const STEPS: [(&str, &str, Step); 4] = [
    ("a workflow file edited", WORKFLOW, end),
    ("a new workflow file", NIGHTLY, nightly),
    ("a workflow file deleted", WORKFLOW, |f| f.remove(WORKFLOW)),
    ("a workflow file under another name", NIGHTLY, |f| f.rename(WORKFLOW, NIGHTLY)),
];

/// Only the branch has changed it, or only `main`.
fn one_side(cases: &mut Merges) {
    for (name, path, change) in STEPS {
        let moved_on = move |f: &Folder| both(f, |f| edit(f, CODE), change);
        cases.taken(name, DIRECTED, change);
        cases.taken(&format!("{name}, and main moved on"), DIRECTED, moved_on);
        cases.taken(&format!("{name}, with the newest main in the branch"), DIRECTED, move |f| {
            moved_on(f)?;
            merge_main(f)
        });
        cases.refused_if(false, &format!("{name}, without the technical director"), &[path, WORKFLOW], change);
        cases.refused_if(false, &format!("{name}, and main moved on, without the technical director"), &[path, WORKFLOW], moved_on);
        cases.taken(&format!("code, and on main {name} since"), PLAIN, move |f| both(f, change, |f| edit(f, CODE)));
        cases.taken(&format!("a document, and on main {name} since"), FAST, move |f| both(f, change, |f| edit(f, PAGE)));
    }
    cases.taken("a workflow file, and main moved on since the branch took it over", DIRECTED, |f| {
        both(f, |f| edit(f, CODE), end)?;
        merge_main(f)?;
        f.on_main(|f| edit(f, PAGE))
    });
    let door = |f: &Folder| f.swap(WORKFLOW, "ubuntu-24.04", "our-mac");
    cases.refused("a workflow file with an open door", &[WORKFLOW], door);
    cases.refused("a workflow file with an open door, and main moved on", &[WORKFLOW], move |f| both(f, |f| edit(f, CODE), door));
}

/// Git merges it without a conflict, and the result is on no branch. The complaint holds one of these names of the file, and
/// says that the branch has to take over `main`.
fn on_no_branch(cases: &mut Merges, name: &str, files: &'static [&'static str], change: impl Fn(&Folder) -> Planted + Send + 'static) {
    let ask = move |f: &Folder| -> Judged {
        f.git(&["merge-tree", "--write-tree", "refs/heads/main", "refs/heads/change"])?;
        let (outcome, wrong) = candidate(f, true)?;
        let said = outcome.complaint().to_lowercase();
        let helps = files.iter().any(|file| said.contains(file)) && said.contains("merge") && said.contains("main");
        Ok(unless(outcome.refused() && helps, &outcome, wrong))
    };
    cases.push(name, false, change, ask);
}

fn put_together(cases: &mut Merges) {
    const NAME: &str = "main and the change edit different lines of a workflow file";
    let taken_over = |f: &Folder| {
        both(f, top, end)?;
        merge_main(f)
    };
    on_no_branch(cases, NAME, &[WORKFLOW], |f| both(f, top, end));
    cases.taken(&format!("{NAME}, and the branch took main over"), DIRECTED, taken_over);
    cases.taken(&format!("{NAME}, the branch took main over, and main moved on"), DIRECTED, move |f| {
        taken_over(f)?;
        f.on_main(|f| edit(f, CODE))
    });
    on_no_branch(cases, &format!("{NAME}, the branch took main over, and main edits the file again"), &[WORKFLOW], move |f| {
        taken_over(f)?;
        f.on_main(|f| f.swap(WORKFLOW, "ubuntu-24.04", "ubuntu-24.04-arm"))
    });
    on_no_branch(cases, "two workflow files, and main has changed the second", &[NIGHTLY], |f| {
        nightly(f)?;
        f.becomes_main()?;
        f.on_main(|f| f.swap(NIGHTLY, "name: Nightly\n", "name: Each night\n"))?;
        end(f)?;
        edit(f, NIGHTLY)
    });
    on_no_branch(cases, "a workflow file that comes out as an older commit of the branch had it", &[WORKFLOW], |f| {
        f.on_main(top)?;
        top(f)?;
        end(f)?;
        f.commit()?;
        f.swap(WORKFLOW, "name: Check it all\n", "name: Check\n")
    });
}

/// Git carries an edit over to the new name of a file.
fn followed(cases: &mut Merges) {
    const DRAFT: &str = "docs/nightly.yml";
    let draft = |f: &Folder| {
        nightly(f)?;
        f.rename(NIGHTLY, DRAFT)?;
        f.becomes_main()
    };
    on_no_branch(cases, "main has renamed the workflow file that the change edits", &[NIGHTLY, WORKFLOW], |f| both(f, |f| f.rename(WORKFLOW, NIGHTLY), end));
    on_no_branch(cases, "the change renames the workflow file that main has edited", &[NIGHTLY, WORKFLOW], |f| both(f, end, |f| f.rename(WORKFLOW, NIGHTLY)));
    on_no_branch(cases, "main has made a workflow file of the draft that the change edits", &[NIGHTLY, DRAFT], move |f| {
        draft(f)?;
        both(f, |f| f.rename(DRAFT, NIGHTLY), |f| edit(f, DRAFT))
    });
    on_no_branch(cases, "the change makes a workflow file of the draft that main has edited", &[NIGHTLY, DRAFT], move |f| {
        draft(f)?;
        both(f, |f| edit(f, DRAFT), |f| f.rename(DRAFT, NIGHTLY))
    });
}

fn no_way_together(cases: &mut Merges) {
    let remove = |f: &Folder| f.remove(WORKFLOW);
    let another = |f: &Folder| f.add(WORKFLOW, "# another line\n");
    cases.conflict("the change deletes the workflow file that main has edited", &[WORKFLOW], move |f| both(f, end, remove));
    cases.conflict("main has deleted the workflow file that the change edits", &[WORKFLOW], move |f| both(f, remove, end));
    cases.conflict("main and the change add something else to a workflow file", &[WORKFLOW], move |f| both(f, end, another));
    // Whether Git keeps both lines or the program doesn't heed this, the file can't go in.
    cases.refused("main and the change add something else to a workflow file, and Git may keep both", &[WORKFLOW], move |f| {
        f.write(".github/.gitattributes", "*.yml merge=union\n")?;
        f.becomes_main()?;
        both(f, end, another)
    });
}

/// Both have changed something, but not the same workflow file.
fn side_by_side(cases: &mut Merges) {
    const SCRIPT: &str = ".github/say.sh";
    cases.taken("a workflow file edited, and main has a new one since", DIRECTED, |f| both(f, nightly, end));
    cases.taken("a new workflow file, and main has edited another since", DIRECTED, |f| both(f, end, nightly));
    cases.taken("a workflow file that main has edited and taken back since", DIRECTED, |f| {
        f.on_main(top)?;
        both(f, |f| f.write(WORKFLOW, WORKFLOW_TEXT), end)
    });
    cases.taken("a change beside the workflow files, and main moved on", DIRECTED, |f| both(f, |f| edit(f, CODE), |f| f.write(".github/README.md", "Ours.\n")));
    cases.taken("a script beside the workflow files, edited on both sides", DIRECTED, |f| {
        f.write(SCRIPT, &text_of(SCRIPT))?;
        f.becomes_main()?;
        both(f, |f| mend(f, SCRIPT), |f| edit(f, SCRIPT))
    });
}

/// The merge leaves the file as `main` has it, so nobody has to agree.
fn same_on_both(cases: &mut Merges) {
    cases.refused("a change of a workflow file that main has too", &[], |f| both(f, top, top));
    cases.taken("code and a change of a workflow file that main has too", PLAIN, |f| {
        both(f, top, top)?;
        edit(f, CODE)
    });
    cases.taken("code and a change of a workflow file that main has too, with more in it", PLAIN, |f| {
        f.on_main(top)?;
        both(f, end, top)?;
        edit(f, CODE)
    });
}

/// The branch took `main` over, but not its workflow file. So the merge would take back what `main` has.
fn undone(cases: &mut Merges) {
    let change = |f: &Folder| {
        both(f, top, |f| edit(f, PAGE))?;
        merge_main(f)?;
        f.write(WORKFLOW, WORKFLOW_TEXT)
    };
    cases.taken("a branch that took main over without its workflow file", DIRECTED, change);
    cases.refused_if(false, "a branch that took main over without its workflow file, without the technical director", &[WORKFLOW], change);
}

/// Nothing of it is left in the merge, so it is an ordinary change.
fn taken_back(cases: &mut Merges) {
    const NEW: &str = ".github/workflows/new.yml";
    let steps: [(&str, Step); 3] = [
        ("a commit that edits a workflow file and one that takes it back", |f| {
            end(f)?;
            f.commit()?;
            f.git(&["revert", "--no-edit", "HEAD"])
        }),
        ("a commit with a new workflow file and one without it", |f| {
            f.write(NEW, WORKFLOW_TEXT)?;
            f.commit()?;
            f.remove(NEW)?;
            f.commit()
        }),
        ("a merge that edits a workflow file and a commit that takes it back", |f| {
            f.git(&["switch", "--quiet", "--create", "side"])?;
            edit(f, OTHERS[1])?;
            f.commit()?;
            f.git(&["switch", "--quiet", "change"])?;
            edit(f, PAGE)?;
            f.commit()?;
            f.git(&["merge", "--quiet", "--no-commit", "side"])?;
            end(f)?;
            f.commit()?;
            f.git(&["checkout", "--quiet", "main", "--", WORKFLOW])?;
            f.commit()
        }),
    ];
    for (name, change) in steps {
        let with_code = move |f: &Folder| {
            change(f)?;
            edit(f, CODE)?;
            f.commit()
        };
        cases.taken(&format!("code after {name}"), PLAIN, with_code);
        cases.taken(&format!("code after {name}, and main moved on"), PLAIN, move |f| {
            with_code(f)?;
            f.on_main(|f| edit(f, "README.md"))
        });
        cases.taken(&format!("code after {name}, and main has edited a workflow file since"), PLAIN, move |f| {
            with_code(f)?;
            f.on_main(top)
        });
    }
    cases.taken("code in a branch that took over another workflow file of main, and main moved on", PLAIN, |f| {
        edit(f, CODE)?;
        f.commit()?;
        f.on_main(end)?;
        f.git(&["merge", "--quiet", "--no-edit", "main"])?;
        f.on_main(|f| edit(f, PAGE))
    });
}

/// No ordinary commit shows it, or the newest one leads past it.
fn taken_back_by_merges(cases: &mut Merges) {
    let steps: [(&str, Step); 2] = [
        ("a merge that edits a workflow file and a merge that takes it back", |f| {
            for (branch, path) in [("one", OTHERS[1]), ("two", OTHERS[3])] {
                f.git(&["switch", "--quiet", "--create", branch, "main"])?;
                edit(f, path)?;
                f.commit()?;
            }
            f.git(&["switch", "--quiet", "change"])?;
            edit(f, CODE)?;
            f.commit()?;
            f.git(&["merge", "--quiet", "--no-commit", "one"])?;
            edit(f, WORKFLOW)?;
            f.commit()?;
            f.git(&["merge", "--quiet", "--no-commit", "two"])?;
            f.git(&["checkout", "--quiet", "main", "--", WORKFLOW])?;
            f.commit()
        }),
        ("a workflow file edited and taken back, under a merge that has main first", |f| {
            edit(f, WORKFLOW)?;
            f.commit()?;
            f.git(&["revert", "--no-edit", "HEAD"])?;
            edit(f, CODE)?;
            f.commit()?;
            f.git(&["switch", "--quiet", "--detach", "main"])?;
            f.git(&["merge", "--quiet", "--no-ff", "--no-edit", "change"])?;
            f.git(&["switch", "--quiet", "--force-create", "change"])
        }),
    ];
    for (name, change) in steps {
        cases.taken(name, PLAIN, change);
        cases.taken(&format!("{name}, and main moved on"), PLAIN, move |f| {
            change(f)?;
            f.on_main(|f| edit(f, "README.md"))
        });
    }
}
