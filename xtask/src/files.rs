//! The files of the repository we stand in, and what git knows about them.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::{fs, io, thread};

/// Copies of other people's libraries that we had to change.
pub const THIRD_PARTY: &str = "third_party/";

/// Every file below a folder, as sorted paths with `/`. A folder that isn't there has none.
pub fn below(top: &str) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    if Path::new(top).is_dir() {
        walk(top.trim_end_matches('/'), &mut found)?;
    }
    found.sort();
    Ok(found)
}

fn walk(folder: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { return Err(io::Error::other(format!("{folder} holds a file whose name is not UTF-8"))) };
        let path = if folder == "." { name.to_owned() } else { format!("{folder}/{name}") };
        let is_folder = entry.file_type()?.is_dir();
        // What builds leave behind, and what the Mac's file window does.
        if matches!(path.as_str(), ".git" | "target" | "out") || name == ".DS_Store" && !is_folder {
            continue;
        }
        if is_folder {
            walk(&path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

pub fn extension(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or("", |(_, e)| e)
}

pub fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

/// A file as Git keeps it, if it is there: of a link the path that it leads to, so that what stands there can't pass for it.
pub fn own(path: &str) -> Option<String> {
    fs::read_link(path).map(|to| to.to_string_lossy().into_owned()).or_else(|_| fs::read_to_string(path)).ok()
}

pub fn git(words: &[&str]) -> Result<String, String> {
    let out = Command::new("git").args(words).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", words.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    String::from_utf8(out.stdout).map_err(|_| format!("git {}: the answer is not UTF-8", words.join(" ")))
}

/// The branch `main`, as it was last fetched. By its full name, because a tag called `origin/main` would win over the short one.
pub fn main() -> Result<&'static str, String> {
    let has = |branch: &&str| git(&["rev-parse", "--quiet", "--verify", branch]).is_ok();
    ["refs/remotes/origin/main", "refs/heads/main"].into_iter().find(has).ok_or("git: there is no branch main to compare with. Fetch it first".into())
}

/// The commit of `main` that a commit grew from. For `HEAD` that means the present state: in a merge that isn't committed yet
/// it already holds what it brings in.
pub fn base(of: &str) -> Result<String, String> {
    let merging = if of == "HEAD" { git(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"]).ok() } else { None };
    let words: Vec<&str> = ["merge-base", main()?, of].into_iter().chain(merging.as_deref().map(str::trim)).collect();
    git(&words).map(|commit| commit.trim().to_owned()).map_err(|_| {
        let has = git(&["cat-file", "-e", &format!("{of}^{{commit}}")]).is_ok();
        let short = || git(&["rev-parse", "--is-shallow-repository"]).is_ok_and(|answer| answer.trim() == "true");
        let why = match has {
            false => format!("this copy doesn't hold the commit {of}. Fetch it first"),
            true if short() => {
                "this copy holds only the last part of the history, and where it left main isn't in it. Run: git fetch --unshallow origin".into()
            }
            true => "this branch and main have no commit in common".into(),
        };
        format!("git: {why}")
    })
}

/// What Git calls a plain file. A program is 100755, a link 120000 and another repository 160000.
pub const PLAIN: &str = "100644";

/// The kind of every file of a commit, in Git's words, and the id of what it holds.
pub fn tree(commit: &str) -> Result<BTreeMap<String, (String, String)>, String> {
    let listed = git(&["ls-tree", "-r", "-z", "--full-tree", commit])?;
    let entry = |line: &str| {
        let (about, path) = line.split_once('\t')?;
        let mut words = about.split(' ');
        Some((path.to_owned(), (words.next()?.to_owned(), words.nth(1)?.to_owned())))
    };
    listed.split_terminator('\0').map(entry).collect::<Option<_>>().ok_or(format!("git: could not list the files of {commit}"))
}

/// Those of these paths where something else than a plain file stands, at a commit or in the working tree.
pub fn odd<'a>(commit: Option<&str>, paths: &[&'a str]) -> Result<Vec<&'a str>, String> {
    let tree = commit.map(tree).transpose()?;
    let holds = |tree: &BTreeMap<String, _>, path: &str| {
        let folder = format!("{path}/");
        tree.range(folder.clone()..).next().is_some_and(|(first, _)| first.starts_with(&folder))
    };
    let is_odd = |path: &&str| match &tree {
        Some(tree) => tree.get(*path).map_or_else(|| holds(tree, path), |(kind, _)| kind != PLAIN),
        None => fs::symlink_metadata(path).is_ok_and(|now| !now.is_file()),
    };
    Ok(paths.iter().copied().filter(is_odd).collect())
}

/// Files as they were at a commit, with None for each that wasn't there. All in one call, because there can be many.
/// It asks for them by the ids of what they hold, because the name of a file can hold a line feed.
pub fn at(commit: &str, paths: &[&str]) -> Result<Vec<Option<String>>, String> {
    let tree = tree(commit)?;
    let ids: Vec<Option<&str>> = paths.iter().map(|path| tree.get(*path).map(|(_, id)| id.as_str())).collect();
    let wanted = ids.iter().flatten().map(|id| format!("{id}\n")).collect();
    let answer = answer(&["cat-file", "--batch"], wanted).map_err(|e| format!("{e}: could not read files of {commit}"))?;
    parts(&answer, &ids).ok_or(format!("git: could not read files of {commit}"))
}

/// What Git answers to an input.
fn answer(words: &[&str], input: String) -> Result<Vec<u8>, String> {
    let failed = |why: &str| format!("git {}: {why}", words.join(" "));
    let mut child = Command::new("git").args(words).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| failed(&e.to_string()))?;
    let mut pipe = child.stdin.take().ok_or(failed("takes no input"))?;
    // Git answers while it reads, so somebody else has to write or both wait forever.
    let writer = thread::spawn(move || pipe.write_all(input.as_bytes()));
    let out = child.wait_with_output().map_err(|e| failed(&e.to_string()))?;
    if matches!(writer.join(), Ok(Ok(()))) && out.status.success() { Ok(out.stdout) } else { Err(failed("didn't work")) }
}

/// The id of a tree that has a plain file with this text at this place, and otherwise what another tree has.
pub fn replaced(tree: &str, path: &str, text: String) -> Result<String, String> {
    let id = |words: &[&str], input: String| answer(words, input).map(|id| String::from_utf8_lossy(&id).trim().to_owned());
    let (name, entry) = match path.split_once('/') {
        Some((folder, rest)) => {
            let below = git(&["rev-parse", "--verify", &format!("{tree}:{folder}")])?;
            (folder, format!("040000 tree {}", replaced(below.trim(), rest, text)?))
        }
        None => (path, format!("{PLAIN} blob {}", id(&["hash-object", "-w", "--stdin"], text)?)),
    };
    let listed = git(&["ls-tree", "-z", tree])?;
    let end = format!("\t{name}");
    let others: String = listed.split_inclusive('\0').filter(|entry| !entry.trim_end_matches('\0').ends_with(&end)).collect();
    id(&["mktree", "-z"], format!("{others}{entry}{end}\0"))
}

/// Takes the answer of `git cat-file --batch` apart: for each id `<id> blob <size>`, the file and a line feed, and no more.
fn parts(mut answer: &[u8], ids: &[Option<&str>]) -> Option<Vec<Option<String>>> {
    let mut found = Vec::new();
    for id in ids {
        let Some(id) = id else {
            found.push(None);
            continue;
        };
        let end = answer.iter().position(|b| *b == b'\n')?;
        let size: usize = str::from_utf8(&answer[..end]).ok()?.strip_prefix(id)?.strip_prefix(" blob ")?.parse().ok()?;
        answer = &answer[end + 1..];
        found.push(Some(String::from_utf8(answer.get(..size)?.to_vec()).ok()?));
        answer = answer.get(size + 1..)?;
    }
    answer.is_empty().then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_an_answer_with_empty_and_missing_files_apart() {
        let answer = b"ab12 blob 4\na\nb\n\ncd34 blob 0\n\n";
        assert_eq!(parts(answer, &[Some("ab12"), None, Some("cd34")]).unwrap(), [Some("a\nb\n".into()), None, Some(String::new())]);
        assert_eq!(parts(answer, &[Some("ab12")]), None);
        assert_eq!(parts(answer, &[Some("cd34"), Some("ab12")]), None);
        assert_eq!(parts(b"ab12 blob 40\nshort", &[Some("ab12")]), None);
    }

    #[test]
    fn a_folder_with_the_name_of_a_file_we_skip_is_read() {
        let top = std::env::temp_dir().join(format!("xtask-below-{}", std::process::id()));
        for folder in ["a", "a/.DS_Store"] {
            fs::create_dir_all(top.join(folder)).unwrap();
            fs::write(top.join(folder).join("b"), "").unwrap();
        }
        fs::write(top.join(".DS_Store"), "").unwrap();
        let top = top.to_str().unwrap();
        assert_eq!(below(top).unwrap(), [format!("{top}/a/.DS_Store/b"), format!("{top}/a/b")]);
        fs::remove_dir_all(top).unwrap();
    }
}
