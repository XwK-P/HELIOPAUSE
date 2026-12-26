//! Every commit of a branch stays readable on `main` for good. So none may carry a private address, and none may begin a
//! history of its own. The addresses here belong to nobody.

use conformance_rules::{Folder, Planted, Wrong};

use crate::merge::{Judged, Merges, PLAIN, candidate, unless};
use crate::plant::{CODE, PAGE, edit};

const ALLOWED: &str = "noreply@anthropic.com";
const OWN: &str = "ada.private@example.invalid";

pub fn add(cases: &mut Merges) {
    addresses(cases);
    in_a_message(cases);
    on_main_already(cases);
    beginnings(cases);
}

/// Commits what there is, in the name of these two.
fn commit_as(f: &Folder, author: &str, committer: &str) -> Planted {
    f.git(&["add", "--all"])?;
    f.git_with(&[("GIT_AUTHOR_EMAIL", author), ("GIT_COMMITTER_EMAIL", committer)], &["commit", "--quiet", "--message", "A step"]).map(|_| ())
}

/// Refused, without telling the address to everyone who can read what the job said.
fn refused(cases: &mut Merges, name: &str, address: &'static str, change: impl Fn(&Folder) -> Planted + Send + 'static) {
    let ask = move |f: &Folder| -> Judged {
        let (outcome, wrong) = candidate(f, true)?;
        let mut wrong = unless(outcome.refused(), &outcome, wrong);
        if outcome.told().to_lowercase().contains(&address.to_lowercase()) {
            wrong.push(Wrong::LetThrough(format!("it repeats the address\n{}", outcome.told())));
        }
        Ok(wrong)
    };
    cases.push(name, false, change, ask);
}

fn addresses(cases: &mut Merges) {
    for (who, author, committer) in [("an author", OWN, ALLOWED), ("a committer", ALLOWED, OWN), ("an author and committer", OWN, OWN)] {
        refused(cases, &format!("{who} with an address of their own"), OWN, move |f| {
            edit(f, CODE)?;
            commit_as(f, author, committer)
        });
        refused(cases, &format!("{who} with an address of their own, in the first of three commits"), OWN, move |f| {
            edit(f, CODE)?;
            commit_as(f, author, committer)?;
            edit(f, PAGE)?;
            f.commit()?;
            edit(f, CODE)
        });
    }
    for address in [
        "noreply@anthropic.com.example.invalid",
        "noreply@github.com.example.invalid",
        "ada@users.noreply.github.com.example.invalid",
        "anthropic.com@example.invalid",
        "noreply+github.com@example.invalid",
        "Ada.Private@Example.Invalid",
    ] {
        refused(cases, &format!("the address {address}"), address, move |f| {
            edit(f, CODE)?;
            commit_as(f, address, ALLOWED)
        });
    }
    for address in [ALLOWED, "nobody@anthropic.com", "noreply@github.com", "0+nobody@users.noreply.github.com"] {
        cases.taken(&format!("the address {address}"), PLAIN, move |f| {
            edit(f, CODE)?;
            commit_as(f, address, address)
        });
    }
    let on_a_side_branch = |f: &Folder| {
        f.git(&["switch", "--quiet", "--create", "side"])?;
        edit(f, CODE)?;
        commit_as(f, OWN, OWN)?;
        f.git(&["switch", "--quiet", "change"])?;
        edit(f, PAGE)?;
        f.commit()?;
        f.git(&["merge", "--quiet", "--no-edit", "side"])
    };
    refused(cases, "an address of its own, in a branch that the change took in", OWN, on_a_side_branch);
    refused(cases, "an address of its own, in a commit that the change took back", OWN, |f| {
        edit(f, CODE)?;
        commit_as(f, OWN, OWN)?;
        f.git(&["revert", "--no-edit", "HEAD"])?;
        edit(f, PAGE)
    });
    refused(cases, "an address of its own, which main has in its list of names", OWN, |f| {
        f.write(".mailmap", &format!("Ada <{ALLOWED}> <{OWN}>\n"))?;
        f.becomes_main()?;
        edit(f, CODE)?;
        commit_as(f, OWN, OWN)
    });
    refused(cases, "an address of its own, and a tag origin/main on that commit", OWN, |f| {
        edit(f, CODE)?;
        commit_as(f, OWN, OWN)?;
        f.git(&["tag", "origin/main"])?;
        edit(f, CODE)
    });
}

fn in_a_message(cases: &mut Merges) {
    cases.taken("an address in the message, which is neither the author's nor the committer's", PLAIN, |f| {
        edit(f, CODE)?;
        f.git(&["add", "--all"])?;
        f.git(&["commit", "--quiet", "--message", &format!("Mend the pump\n\nCo-Authored-By: Ada <{OWN}>")])
    });
}

fn on_main_already(cases: &mut Merges) {
    cases.taken("an address of its own in the last commit of main", PLAIN, |f| {
        edit(f, PAGE)?;
        commit_as(f, OWN, OWN)?;
        f.git(&["branch", "--force", "main"])?;
        edit(f, CODE)
    });
    cases.taken("an address of its own in a commit of main, which the change took over", PLAIN, |f| {
        edit(f, CODE)?;
        f.commit()?;
        f.git(&["switch", "--quiet", "main"])?;
        edit(f, PAGE)?;
        commit_as(f, OWN, OWN)?;
        f.git(&["switch", "--quiet", "change"])?;
        f.git(&["merge", "--quiet", "--no-edit", "main"])
    });
}

fn beginnings(cases: &mut Merges) {
    let alone = |f: &Folder| {
        f.git(&["switch", "--quiet", "--orphan", "other"])?;
        f.write("crates/other/src/lib.rs", "//! From elsewhere.\n")?;
        f.commit()
    };
    cases.refused("a commit without a parent", &[], move |f| {
        alone(f)?;
        f.git(&["branch", "--force", "change"])
    });
    cases.refused("a commit without a parent, with everything that main has", &[], |f| {
        edit(f, CODE)?;
        f.git(&["add", "--all"])?;
        f.git(&["switch", "--quiet", "--detach"])?;
        let tree = f.git_says(&["write-tree"])?;
        let commit = f.git_says(&["commit-tree", "-m", "All of it", &tree])?;
        f.git(&["branch", "--force", "change", &commit])?;
        f.git(&["reset", "--quiet", "--hard"])
    });
    cases.refused("a history of its own, which the change took in", &[], move |f| {
        alone(f)?;
        f.git(&["switch", "--quiet", "change"])?;
        f.git(&["merge", "--quiet", "--no-edit", "--allow-unrelated-histories", "other"])
    });
}
