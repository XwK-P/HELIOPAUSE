//! What `main` would be with one change merged, made and judged without checking anything out (docs/tech/07, section 7).
//! It runs from `main`, so nothing here comes from the change but data.

use std::collections::BTreeSet;
use std::process::Command;

use crate::register::history::{self, DECISIONS};
use crate::{files, guard, lock, workflows};

const DOCUMENTS: &str = "docs/";
/// What no program reads. A script or a table of numbers in `docs/` is something else.
const READING: [&str; 6] = ["md", "png", "jpg", "jpeg", "svg", "webp"];
/// Its tables name the documents that the checks come from, and only the check of the register reads them there.
const REGISTER: &str = "conformance/register/";
const LOCK: &str = "Cargo.lock";
/// Addresses that belong to nobody: the ends of those GitHub gives out, and of ours.
const NOBODY: [&str; 2] = ["@users.noreply.github.com", "@anthropic.com"];
const GITHUB: [&str; 2] = ["noreply@github.com", "git@github.com"];
/// Whoever starts the merge job says with these words that the technical director agreed, or the owner of an address in it.
const DIRECTOR: &str = "--technical-director";
const OWNER: &str = "--owner-agreed";
pub const AGREED: [&str; 2] = [DIRECTOR, OWNER];

/// Makes the commit and prints what the merge job has to know about it, a line each.
pub fn run(commit: &str, message: &str, agreed: &[&str]) -> Vec<String> {
    match make(commit, message, agreed) {
        Ok(candidate) => {
            println!("{candidate}");
            Vec::new()
        }
        Err(problems) => problems,
    }
}

fn make(commit: &str, message: &str, agreed: &[&str]) -> Result<String, Vec<String>> {
    let one = |problem: String| vec![problem];
    let message = files::read(message).map_err(one)?;
    if holds_address(&message) {
        return Err(one("the title of the pull request holds somebody's address, and would show it for good. Take it out".into()));
    }
    let main = id(files::main().map_err(one)?).map_err(one)?;
    let head = id(commit).map_err(|_| one(format!("this copy doesn't hold the commit {commit}. Fetch it first")))?;
    let unfit = unfit(&main, &head, agreed.contains(&OWNER)).map_err(one)?;
    if !unfit.is_empty() {
        return Err(unfit);
    }
    let tree = merged(&main, &head)?;
    let candidate = files::git(&["commit-tree", &tree, "-p", &main, "-p", &head, "-m", message.trim()]).map_err(one)?;
    let candidate = candidate.trim();
    let guard::Between { changed, protected } = guard::between(&main, candidate).map_err(one)?;
    if changed.is_empty() {
        return Err(one("changes nothing on main, which has all of it already".into()));
    }
    let problems = guard::check_commit(candidate);
    if !problems.is_empty() {
        return Err(problems);
    }
    if let Some(path) = protected.first().filter(|_| !agreed.contains(&DIRECTOR)) {
        return Err(one(format!("touches {path}, which is protected. Only the technical director asks for that, with {DIRECTOR}")));
    }
    if let Some(what) = guard::rebuilt(&main, candidate).map_err(one)?.first().filter(|_| !agreed.contains(&DIRECTOR)) {
        return Err(one(format!("changes {what}, and the program that judges is built from that. Only the technical director asks for that, with {DIRECTOR}")));
    }
    // GitHub lets the merge job push a workflow file only if a branch has the very same one. That of the change has its own
    // files, so only one that Git put together from both sides, or put in another place, is on none.
    let (merged, branch) = (files::tree(candidate).map_err(one)?, files::tree(&head).map_err(one)?);
    let is_on_none = |path: &&String| path.starts_with(workflows::FOLDER) && merged.get(*path).is_some_and(|file| branch.get(*path) != Some(file));
    if let Some(path) = changed.iter().find(is_on_none) {
        return Err(one(format!("{path}: main changed it too. Merge main into the branch and ask again. GitHub takes only a workflow file that a branch has")));
    }
    // The tables of checks can't change here without conformance/register/ids.toml, and the fast checks compare the two.
    let is_reading = |path: &String| path.starts_with(DOCUMENTS) && READING.contains(&files::extension(path));
    let checks = if changed.iter().all(is_reading) && !may_be_opened(&changed, candidate).map_err(one)? { "fast" } else { "full" };
    Ok(format!("main={main}\ncommit={candidate}\nchecks={checks}"))
}

/// Whether code of ours could open one of these documents: its name stands at the end of a text in quotes in any file that
/// isn't a document, whatever stands before it, or a link or another repository could lead there under any name.
fn may_be_opened(documents: &BTreeSet<String>, commit: &str) -> Result<bool, String> {
    let tree = files::tree(commit)?;
    let is_plain = |path: &String| tree.get(path).is_none_or(|(kind, _)| kind == files::PLAIN);
    if tree.values().any(|(kind, _)| !kind.starts_with("100")) || !documents.iter().all(is_plain) {
        return Ok(true);
    }
    let names: BTreeSet<&str> = documents.iter().filter_map(|path| path.rsplit('/').next()).collect();
    let names = names.iter().flat_map(|name| ["\"", "'"].map(|quote| format!("{name}{quote}")));
    let out = Command::new("git")
        .args(["grep", "--name-only", "-z", "--fixed-strings"])
        .args(names.flat_map(|name| ["-e".to_owned(), name]))
        .args([commit, "--", ":(top)", &format!(":(top,exclude){DOCUMENTS}")])
        .output();
    let is_table = |path: &str| path.starts_with(REGISTER) && path.ends_with(".toml") && !path.ends_with("Cargo.toml");
    match out.map_err(|e| format!("git: {e}"))? {
        found if found.status.success() => {
            let found = String::from_utf8_lossy(&found.stdout);
            Ok(found.split_terminator('\0').any(|path| !path.split_once(':').is_some_and(|(_, path)| is_table(path))))
        }
        none if none.status.code() == Some(1) => Ok(false),
        failed => Err(format!("git grep: {}", String::from_utf8_lossy(&failed.stderr).trim())),
    }
}

/// Every commit of a branch stays readable on `main` for good. So none may carry a person's address without their word,
/// which the message doesn't repeat, or bring a history of its own.
fn unfit(main: &str, head: &str, owner_agreed: bool) -> Result<Vec<String>, String> {
    let commits = files::git(&["log", "-z", "--format=%h%x00%P%x00%ae%x00%ce%x00%an%n%cn%n%B", &format!("{main}..{head}")])?;
    let parts: Vec<&str> = commits.split_terminator('\0').collect();
    let mut found = Vec::new();
    for part in parts.chunks(5) {
        let [commit, parents, author, committer, words] = part else { return Err(format!("git log: {}", part.join(" "))) };
        if !owner_agreed && (![author, committer].into_iter().all(|address| is_nobody(address)) || holds_address(words)) {
            found.push(format!(
                "commit {commit} carries somebody's own address, and would show it for good. Write it again with a noreply address, or ask its owner"
            ));
        }
        if parents.is_empty() {
            found.push(format!("commit {commit} begins a history of its own, which has no place on main"));
        }
    }
    Ok(found)
}

fn is_nobody(address: &str) -> bool {
    GITHUB.contains(&address) || NOBODY.iter().any(|end| address.ends_with(end))
}

/// Whether a text holds an address that isn't nobody's: `name@place.end`, and the end is a word. So `actions/checkout@v7.0.1`
/// is none.
fn holds_address(text: &str) -> bool {
    text.match_indices('@').any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + 1..]);
        let is_part = |c: char| c.is_alphanumeric() || "._%+-".contains(c);
        let name = &before[before.trim_end_matches(|c| is_part(c) || "[]".contains(c)).len()..];
        let place = after[..after.find(|c| !is_part(c)).unwrap_or(after.len())].trim_end_matches(['.', '-']);
        let is_place = place.rsplit_once('.').is_some_and(|(_, end)| end.chars().count() > 1 && end.chars().all(char::is_alphabetic));
        !name.is_empty() && is_place && !is_nobody(&format!("{name}@{place}"))
    })
}

fn id(name: &str) -> Result<String, String> {
    files::git(&["rev-parse", "--quiet", "--verify", &format!("{name}^{{commit}}")]).map(|id| id.trim().to_owned())
}

/// The tree of the two merged. Git prints one also if they conflict, with the marks of the conflict in its files, and only
/// its exit code tells. `Move` in the merge job checks what comes out without this program.
fn merged(main: &str, head: &str) -> Result<String, Vec<String>> {
    let words = ["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", main, head];
    let out = Command::new("git").args(words).output().map_err(|e| vec![format!("git: {e}")])?;
    let said = String::from_utf8_lossy(&out.stdout);
    let mut parts = said.split_terminator('\0');
    let (mut tree, mut problems) = match (out.status.code(), parts.next()) {
        (Some(0 | 1), Some(tree)) => (tree.to_owned(), Vec::new()),
        _ => return Err(vec![format!("git merge-tree: {}", String::from_utf8_lossy(&out.stderr).trim())]),
    };
    for path in parts {
        match joined(main, head, path) {
            Ok(text) => tree = files::replaced(&tree, path, text).map_err(|e| vec![e])?,
            Err(why) => problems.push(format!("{path}: conflicts with main{why}. Merge main into the branch and ask again")),
        }
    }
    if problems.is_empty() { Ok(tree) } else { Err(problems) }
}

/// A file that Git can't merge, though both sides may only have added something. Fails with the reason if somebody has to look.
fn joined(main: &str, head: &str, path: &str) -> Result<String, String> {
    let sides = || Ok::<_, String>([text(&files::base(head)?, path)?, text(main, path)?, text(head, path)?]);
    let join = match path {
        LOCK => lock::joined,
        DECISIONS => history::joined,
        _ => return Err(String::new()),
    };
    let [before, ours, theirs] = sides()?;
    join(&before, &ours, &theirs).map_err(|why| format!(", and {why}"))
}

fn text(tree: &str, path: &str) -> Result<String, String> {
    files::at(tree, &[path]).map(|texts| texts.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_shows_in_any_text_but_those_of_nobody() {
        for text in ["Ann <ann@example.org>", "mail ann.b+c@mail.example.org.", "ann@example.org", "(ann@example.org)"] {
            assert!(holds_address(text), "{text}");
        }
        for text in [
            "Co-Authored-By: Claude <noreply@anthropic.com>",
            "<1+github-actions[bot]@users.noreply.github.com>",
            "actions/checkout@v7.0.1 and toml@1.2.3",
            "git@github.com:a/b.git",
            "HEAD@{1}, @ann, a @ b.org",
        ] {
            assert!(!holds_address(text), "{text}");
        }
    }
}
