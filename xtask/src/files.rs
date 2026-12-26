//! The files of the repository we stand in, and what git knows about them.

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

/// Files as they were at a commit, with None for each that wasn't there. All in one call, because there can be many.
pub fn at(commit: &str, paths: &[&str]) -> Result<Vec<Option<String>>, String> {
    let mut child = Command::new("git").args(["cat-file", "--batch"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| format!("git: {e}"))?;
    let wanted: String = paths.iter().map(|p| format!("{commit}:{p}\n")).collect();
    let mut pipe = child.stdin.take().ok_or("git takes no input")?;
    // Git answers while it reads, so somebody else has to write or both wait forever.
    let writer = thread::spawn(move || pipe.write_all(wanted.as_bytes()));
    let out = child.wait_with_output().map_err(|e| format!("git: {e}"))?;
    if !matches!(writer.join(), Ok(Ok(()))) || !out.status.success() {
        return Err(format!("git: could not read files of {commit}"));
    }
    parts(&out.stdout, paths).ok_or(format!("git: could not read files of {commit}"))
}

/// Takes the answer of `git cat-file --batch` apart: `<hash> blob <size>`, the file, a line feed; or `<name> missing`.
fn parts(mut answer: &[u8], paths: &[&str]) -> Option<Vec<Option<String>>> {
    let mut found = Vec::new();
    for _ in paths {
        let end = answer.iter().position(|b| *b == b'\n')?;
        let head = str::from_utf8(&answer[..end]).ok()?;
        answer = &answer[end + 1..];
        if head.ends_with(" missing") {
            found.push(None);
            continue;
        }
        let size: usize = head.rsplit(' ').next()?.parse().ok()?;
        found.push(Some(String::from_utf8(answer.get(..size)?.to_vec()).ok()?));
        answer = answer.get(size + 1..)?;
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_an_answer_with_empty_and_missing_files_apart() {
        let answer = "ab12 blob 4\na\nb\n\nmain:x y missing\nab12 blob 0\n\n";
        assert_eq!(parts(answer.as_bytes(), &["a", "x y", "c"]).unwrap(), [Some("a\nb\n".into()), None, Some(String::new())]);
        assert_eq!(parts(b"ab12 blob 40\nshort", &["a"]), None);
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
