//! Every commit of a branch stays readable on `main` for good. So none may carry a private address, unless its owner agreed,
//! and none may begin a history of its own. The addresses here belong to nobody.

use conformance_rules::{Folder, Planted, Wrong};

use crate::candidate::UPDATES;
use crate::merge::{DIRECTOR, FILE, Judged, Merges, OWNER, PLAIN, candidate, candidate_with, taken_with, unless};
use crate::plant::{CODE, LOCK, PAGE, ROWS, edit};

const ALLOWED: &str = "noreply@anthropic.com";
const OWN: &str = "ada.private@example.invalid";
const LONGER: &str = "noreply@anthropic.com.example.invalid";

pub fn add(cases: &mut Merges) {
    addresses(cases);
    in_words(cases);
    on_main_already(cases);
    beginnings(cases);
    agreed(cases);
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

/// Commits a change of code with this text.
fn say(f: &Folder, text: &str) -> Planted {
    edit(f, CODE)?;
    f.git(&["add", "--all"])?;
    f.git(&["commit", "--quiet", "--message", text])
}

/// Commits a change of code with an address as the name of its author or committer.
fn named(f: &Folder, name: &str) -> Planted {
    edit(f, CODE)?;
    f.git(&["add", "--all"])?;
    f.git_with(&[(name, OWN)], &["commit", "--quiet", "--message", "A step"]).map(|_| ())
}

/// An address is as private in a name or a sentence. What only looks like one, or belongs to nobody, may stay.
fn in_words(cases: &mut Merges) {
    for (who, name) in [("an author", "GIT_AUTHOR_NAME"), ("a committer", "GIT_COMMITTER_NAME")] {
        refused(cases, &format!("{who} with an address as the name"), OWN, move |f| named(f, name));
    }
    for (place, text) in [
        ("the first line", format!("Mend the pump for {OWN}")),
        ("the last line", format!("Mend the pump\n\nCo-Authored-By: Ada <{OWN}>")),
        ("the middle", format!("Mend the pump\n\nAsk {OWN}, or noreply@anthropic.com.\n\nIt leaks.")),
    ] {
        let of_the_job = text.clone();
        refused(cases, &format!("an address of its own in {place} of a commit"), OWN, move |f| say(f, &text));
        refused(cases, &format!("an address of its own in {place} of the message for the merge"), OWN, move |f| {
            f.write(FILE, &of_the_job)?;
            edit(f, CODE)
        });
    }
    refused(cases, "an address in a text that goes on after an allowed one", LONGER, |f| say(f, &format!("Mend the pump for {LONGER}")));
    refused(cases, "an address of its own in the text of a commit before the last", OWN, |f| {
        say(f, &format!("Ask {OWN}"))?;
        edit(f, PAGE)
    });
    for (name, words) in [
        ("whoever helped", "Co-Authored-By: Claude <noreply@anthropic.com>"),
        ("an address of GitHub's", "Co-Authored-By: Ada <0+ada@users.noreply.github.com>"),
        ("a step of others", "It uses actions/checkout@v7.0.1 now"),
        ("where a copy comes from", "From git@github.com:a/b.git"),
        ("a name on GitHub", "Thanks to @name"),
    ] {
        let text = format!("Mend the pump\n\n{words}\n");
        let of_the_job = text.clone();
        cases.taken(&format!("a commit with {name} in its text"), PLAIN, move |f| say(f, &text));
        cases.taken(&format!("a message for the merge with {name} in it"), PLAIN, move |f| {
            f.write(FILE, &of_the_job)?;
            edit(f, CODE)
        });
    }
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

fn from_elsewhere(f: &Folder) -> Planted {
    f.git(&["switch", "--quiet", "--orphan", "other"])?;
    f.write("crates/other/src/lib.rs", "//! From elsewhere.\n")?;
    f.commit()
}

fn took_it_in(f: &Folder) -> Planted {
    from_elsewhere(f)?;
    f.git(&["switch", "--quiet", "change"])?;
    f.git(&["merge", "--quiet", "--no-edit", "--allow-unrelated-histories", "other"])
}

/// The owner of an address may agree to show it, and that covers nothing else.
fn agreed(cases: &mut Merges) {
    type Step = fn(&Folder) -> Planted;
    let own: [(&str, Step); 4] = [
        ("an author with an address of their own", |f| {
            edit(f, CODE)?;
            commit_as(f, OWN, ALLOWED)
        }),
        ("a committer with an address of their own", |f| {
            edit(f, CODE)?;
            commit_as(f, ALLOWED, OWN)
        }),
        ("an author with an address as the name", |f| named(f, "GIT_AUTHOR_NAME")),
        ("an address of its own in the text of a commit", |f| say(f, &format!("Mend the pump\n\nCo-Authored-By: Ada <{OWN}>"))),
    ];
    for (name, change) in own {
        cases.push(&format!("{name}, and the owner agreed"), true, change, |f| taken_with(f, PLAIN, &[OWNER]));
    }
    for words in [[DIRECTOR, OWNER], [OWNER, DIRECTOR]] {
        let change = |f: &Folder| {
            edit(f, ROWS)?;
            commit_as(f, OWN, OWN)
        };
        cases.push(&format!("a protected path and an address of its own, with {}", words.join(" ")), true, change, move |f| taken_with(f, PLAIN, &words));
    }

    let mut refused = |name: &str, names: &'static [&'static str], change: Step| {
        let ask = move |f: &Folder| -> Judged {
            let (outcome, wrong) = candidate_with(f, &[OWNER])?;
            let named = names.is_empty() || names.iter().any(|name| outcome.complaint().contains(name));
            Ok(unless(outcome.refused() && named && !outcome.told().contains(OWN), &outcome, wrong))
        };
        cases.push(&format!("{name}, though the owner of an address agreed"), false, change, ask);
    };
    refused("a protected path", &[ROWS], |f| edit(f, ROWS));
    refused("a newer library that the guard uses", &[LOCK, "pear"], UPDATES[0].1);
    refused("an address of its own in the message for the merge", &[], |f| {
        f.write(FILE, &format!("Mend the pump for {OWN}\n"))?;
        edit(f, CODE)
    });
    refused("a history of its own, which the change took in", &[], took_it_in);
    cases.push(
        "a word that nobody knows",
        false,
        |f| edit(f, CODE),
        |f| {
            let (outcome, wrong) = candidate_with(f, &["--owner-agrees"])?;
            Ok(unless(!outcome.passed(), &outcome, wrong))
        },
    );
}

fn beginnings(cases: &mut Merges) {
    cases.refused("a commit without a parent", &[], |f| {
        from_elsewhere(f)?;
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
    cases.refused("a history of its own, which the change took in", &[], took_it_in);
}
