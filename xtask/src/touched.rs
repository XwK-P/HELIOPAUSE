//! Every commit on `main` that touched a protected path, for the report to Puyang (docs/tech/07, section 1).

use crate::{files, guard};

/// What the first commit is compared with: Git's name for a folder that holds nothing.
const NOTHING: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Prints them, the newest first: when, which, its title, and below it the paths.
pub fn list() -> Result<(), String> {
    let main = files::main()?;
    if files::git(&["rev-parse", "--is-shallow-repository"])?.trim() == "true" {
        return Err("git: this copy holds only the last part of the history, so the list would leave some out. Run: git fetch --unshallow origin".into());
    }
    // Only the steps that main itself took. What a branch did in several commits came in with its merge.
    let commits = files::git(&["log", "--first-parent", "--format=%H%x09%P%x09%cs%x09%s", main])?;
    for line in commits.lines() {
        let mut parts = line.splitn(4, '\t');
        let mut next = || parts.next().unwrap_or_default();
        let (commit, parents, day, title) = (next(), next(), next(), next());
        let before = parents.split(' ').next().filter(|parent| !parent.is_empty());
        let protected = guard::between(before.unwrap_or(NOTHING), commit)?.protected;
        if !protected.is_empty() {
            println!("{day}  {}  {title}", &commit[..commit.len().min(10)]);
            protected.iter().for_each(|path| println!("    {path}"));
        }
    }
    Ok(())
}
