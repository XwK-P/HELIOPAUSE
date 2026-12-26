//! What `main` would be with one change merged, made and judged without checking anything out (docs/tech/07, section 7).
//! It runs from `main`, so nothing here comes from the change but data.

use std::collections::BTreeSet;
use std::process::Command;

use crate::{files, guard, workflows};

const DOCUMENTS: &str = "docs/";
/// What no program reads. A script or a table of numbers in `docs/` is something else.
const READING: [&str; 6] = ["md", "png", "jpg", "jpeg", "svg", "webp"];
/// Addresses that belong to nobody: the ends of those GitHub gives out, and of ours.
const NOBODY: [&str; 2] = ["@users.noreply.github.com", "@anthropic.com"];
const GITHUB: &str = "noreply@github.com";
/// Whoever starts the merge job says with this word that the technical director agreed.
pub const AGREED: &str = "--technical-director";

/// Makes the commit and prints what the merge job has to know about it, a line each.
pub fn run(commit: &str, message: &str, agreed: bool) -> Vec<String> {
    match make(commit, message, agreed) {
        Ok(candidate) => {
            println!("{candidate}");
            Vec::new()
        }
        Err(problems) => problems,
    }
}

fn make(commit: &str, message: &str, agreed: bool) -> Result<String, Vec<String>> {
    let one = |problem: String| vec![problem];
    let message = files::read(message).map_err(one)?;
    let main = id(files::main().map_err(one)?).map_err(one)?;
    let head = id(commit).map_err(|_| one(format!("this copy doesn't hold the commit {commit}. Fetch it first")))?;
    let unfit = unfit(&main, &head).map_err(one)?;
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
    if let Some(path) = protected.first().filter(|_| !agreed) {
        return Err(one(format!("touches {path}, which is protected. Only the technical director asks for that, with {AGREED}")));
    }
    // GitHub doesn't let the merge job's own token change these, so a person's has to merge the commit that was tested.
    let workflow = changed.iter().find(|path| path.starts_with(workflows::FOLDER));
    if let Some(path) = workflow.filter(|_| files::git(&["merge-base", "--is-ancestor", &main, &head]).is_err()) {
        return Err(one(format!("changes {path}, a workflow, and doesn't hold the newest main. Merge main into the branch first")));
    }
    // The tables of checks can't change here without conformance/register/ids.toml, and the fast checks compare the two.
    let is_reading = |path: &String| path.starts_with(DOCUMENTS) && READING.contains(&files::extension(path));
    let checks = if changed.iter().all(is_reading) && !is_opened(&changed, candidate).map_err(one)? { "fast" } else { "full" };
    Ok(format!("main={main}\ncommit={candidate}\nchecks={checks}\nby-hand={}", workflow.is_some()))
}

/// Whether code of ours opens one of these documents, which shows as its path at the end of a text in quotes.
fn is_opened(documents: &BTreeSet<String>, commit: &str) -> Result<bool, String> {
    let names = documents.iter().flat_map(|path| ["-e".to_owned(), format!("{path}\"")]);
    let out = Command::new("git").args(["grep", "--quiet", "--fixed-strings"]).args(names).args([commit, "--", "*.rs"]).output();
    match out.map_err(|e| format!("git: {e}"))? {
        found if found.status.success() => Ok(true),
        none if none.status.code() == Some(1) => Ok(false),
        failed => Err(format!("git grep: {}", String::from_utf8_lossy(&failed.stderr).trim())),
    }
}

/// Every commit of a branch stays readable on `main` for good. So none may carry a person's address, which the message
/// doesn't repeat, or bring a history of its own.
fn unfit(main: &str, head: &str) -> Result<Vec<String>, String> {
    let commits = files::git(&["log", "--format=%h%x09%P%x09%ae%x09%ce", &format!("{main}..{head}")])?;
    let nobody = |address: &str| address == GITHUB || NOBODY.iter().any(|end| address.ends_with(end));
    let mut found = Vec::new();
    for line in commits.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        let [commit, parents, addresses @ ..] = &parts[..] else { return Err(format!("git log: {line}")) };
        if !addresses.iter().all(|address| nobody(address)) {
            found.push(format!("commit {commit} carries somebody's own address, and would show it for good. Write it again with a noreply address"));
        }
        if parents.is_empty() {
            found.push(format!("commit {commit} begins a history of its own, which has no place on main"));
        }
    }
    Ok(found)
}

fn id(name: &str) -> Result<String, String> {
    files::git(&["rev-parse", "--quiet", "--verify", &format!("{name}^{{commit}}")]).map(|id| id.trim().to_owned())
}

/// The tree of the two merged. Git prints one also if they conflict, with the marks of the conflict in its files, and only
/// its exit code tells.
fn merged(main: &str, head: &str) -> Result<String, Vec<String>> {
    let words = ["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", main, head];
    let out = Command::new("git").args(words).output().map_err(|e| vec![format!("git: {e}")])?;
    let said = String::from_utf8_lossy(&out.stdout);
    let mut parts = said.split_terminator('\0');
    match (out.status.code(), parts.next()) {
        (Some(0), Some(tree)) => Ok(tree.to_owned()),
        (Some(1), Some(_)) => Err(parts.map(|path| format!("{path}: conflicts with main. Merge main into the branch and ask again")).collect()),
        _ => Err(vec![format!("git merge-tree: {}", String::from_utf8_lossy(&out.stderr).trim())]),
    }
}
