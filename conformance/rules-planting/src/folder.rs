//! A planted repository in a temporary folder.

use std::collections::BTreeMap;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, io};

use crate::odd::{NO_LINK, OTHER_LETTERS};

/// Whether a copy could be made as its case describes it.
pub type Planted = Result<(), String>;

const MERGE: [&str; 5] = ["merge", "--quiet", "--no-ff", "--no-commit", "main"];
/// Fails if no merge is in progress.
const MERGING: [&str; 4] = ["rev-parse", "--quiet", "--verify", "MERGE_HEAD"];

/// Deleted when it goes out of scope.
pub struct Folder(PathBuf);

impl Folder {
    /// # Panics
    /// If the temporary folder can't be written, because then nothing here can be measured.
    pub fn new() -> Folder {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("conformance-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = env::temp_dir().join(name);
        fs::create_dir_all(&path).expect("the temporary folder can be written");
        Folder(path)
    }

    /// # Panics
    /// As `new`.
    pub fn copy(&self) -> Folder {
        let copy = Folder::new();
        copy_into(&self.0, &copy.0).expect("a planted folder can be copied");
        if copy.0.join(".git").is_dir() {
            // Git tells unchanged files by their dates, and those of a copy are new. A failure only costs time.
            let _ = copy.git(&["update-index", "-q", "--refresh"]);
        }
        copy
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Copies files and folders of another place to the same paths here, such as crates of our own repository. What stood at
    /// these paths goes first, also if the other place has nothing there. So this undoes what a case has planted.
    pub fn take(&self, from: &Path, paths: &[&str]) -> Planted {
        paths.iter().try_for_each(|path| take(&from.join(path), &self.0.join(path)).map_err(|e| format!("{path}: {e}")))
    }

    pub fn read(&self, path: &str) -> Result<String, String> {
        fs::read_to_string(self.0.join(path)).map_err(|e| format!("{path}: {e}"))
    }

    pub fn write(&self, path: &str, text: &str) -> Planted {
        self.write_bytes(path, text.as_bytes())
    }

    pub fn write_bytes(&self, path: &str, bytes: &[u8]) -> Planted {
        let full = self.0.join(path);
        let folder = full.parent().map_or(Ok(()), fs::create_dir_all);
        folder.and_then(|()| fs::write(&full, bytes)).map_err(|e| format!("{path}: {e}"))?;
        self.stands_as(path)
    }

    /// Where `Docs` and `docs` are one folder, a new name can land on an old one, and no error says so. The case would then not
    /// be what its name says.
    fn stands_as(&self, path: &str) -> Planted {
        let mut folder = self.0.clone();
        for name in Path::new(path) {
            let mut there = fs::read_dir(&folder).map_err(|e| format!("{path}: {e}"))?;
            if !there.any(|entry| entry.is_ok_and(|entry| entry.file_name() == name)) {
                return Err(format!("{path}: {} {OTHER_LETTERS}", name.display()));
            }
            folder.push(name);
        }
        Ok(())
    }

    /// Adds to the end of a file, or starts one.
    pub fn add(&self, path: &str, text: &str) -> Planted {
        let before = if self.0.join(path).exists() { self.read(path)? } else { String::new() };
        self.write(path, &(before + text))
    }

    /// Replaces a text that stands in the file exactly once.
    pub fn swap(&self, path: &str, from: &str, to: &str) -> Planted {
        let text = self.read(path)?;
        match text.matches(from).count() {
            1 => self.write(path, &text.replace(from, to)),
            n => Err(format!("{path} holds {from:?} {n} times, not once")),
        }
    }

    pub fn remove(&self, path: &str) -> Planted {
        fs::remove_file(self.0.join(path)).map_err(|e| format!("{path}: {e}"))
    }

    pub fn rename(&self, from: &str, to: &str) -> Planted {
        let text = self.read(from)?;
        self.write(to, &text)?;
        self.remove(from)
    }

    /// Puts a symbolic link at `path`, not staged. Git makes it, because on Windows a test may not.
    pub fn link(&self, path: &str, target: &str) -> Planted {
        self.write(".git/target", target)?;
        let id = output(Command::new("git").args(["hash-object", "-w", "--no-filters", ".git/target"]).current_dir(&self.0))?;
        self.git(&["update-index", "--add", "--cacheinfo", &format!("120000,{},{path}", id.trim())])?;
        self.git(&["checkout-index", "--force", "--", path])?;
        self.git(&["reset", "--quiet"])?;
        self.stands_as(path)?;
        self.leads_to(path, target)
    }

    /// Where links are switched off, Git writes a plain file with the path in it, and the case would test something else.
    pub(crate) fn leads_to(&self, path: &str, target: &str) -> Planted {
        // Windows writes the path with separators of its own.
        let reads = |link: &Path| link.to_string_lossy().replace(MAIN_SEPARATOR, "/") == target;
        if fs::read_link(self.0.join(path)).is_ok_and(|link| reads(&link)) { Ok(()) } else { Err(format!("{path}: {NO_LINK} {target:?}")) }
    }

    pub fn git(&self, words: &[&str]) -> Planted {
        self.git_with(&[], words).map(|_| ())
    }

    /// What Git prints, without the end of the last line.
    pub fn git_says(&self, words: &[&str]) -> Result<String, String> {
        self.git_with(&[], words).map(|text| text.trim_end_matches('\n').into())
    }

    /// Runs Git with some environment variables.
    pub fn git_with(&self, variables: &[(&str, &str)], words: &[&str]) -> Result<String, String> {
        let mut git = Command::new("git");
        for (key, value) in [("user.name", "Test"), ("user.email", "noreply@anthropic.com"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")] {
            git.arg("-c").arg(format!("{key}={value}"));
        }
        output(git.args(words).envs(variables.iter().copied()).current_dir(&self.0))
    }

    /// Every file in this place but those of Git, with its bytes. A link counts as its target.
    pub fn files_in(&self, place: &str) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let mut all = BTreeMap::new();
        read_into(&self.0.join(place), "", &mut all).map_err(|e| format!("{place}: {e}"))?;
        Ok(all)
    }

    /// Puts everything on the branch `main`, and starts a branch for the change.
    pub fn becomes_main(&self) -> Planted {
        if self.0.join(".git").is_dir() {
            self.commit()?;
            return self.git(&["branch", "--force", "main"]);
        }
        self.git(&["init", "--quiet", "--initial-branch=main", "--template="])?;
        self.commit()?;
        self.git(&["switch", "--quiet", "--create", "change"])
    }

    pub fn commit(&self) -> Planted {
        self.git(&["add", "--all"])?;
        self.git(&["commit", "--quiet", "--no-verify", "--message", "A step"])
    }

    /// Commits the change and goes back to `main`, which has nothing of it. Gives the id of the commit.
    pub fn leave_for_main(&self) -> Result<String, String> {
        self.commit()?;
        let id = self.git_says(&["rev-parse", "HEAD"])?;
        self.git(&["switch", "--quiet", "main"])?;
        Ok(id)
    }

    /// Takes a step on `main`, after the branch left it. What the branch has must be committed.
    pub fn on_main(&self, step: impl Fn(&Folder) -> Planted) -> Planted {
        self.git(&["switch", "--quiet", "main"])?;
        step(self)?;
        self.commit()?;
        self.git(&["switch", "--quiet", "change"])
    }

    /// Merges `main` and stops before the commit, with everything staged.
    pub fn merge_main(&self) -> Planted {
        self.git(&MERGE)?;
        self.git(&MERGING)
    }

    /// The same where both have changed the same lines. These files then stay as the branch has them.
    pub fn merge_main_but_keep(&self, files: &[&str]) -> Planted {
        if self.git(&MERGE).is_ok() {
            return Err("main merged without a conflict".into());
        }
        self.git(&[&["checkout", "--quiet", "HEAD", "--"], files].concat())?;
        // Fails if there is a conflict in another file.
        self.git(&["write-tree"])?;
        self.git(&MERGING)
    }

    /// Writes `Cargo.lock` as Cargo does.
    pub fn lock(&self) -> Planted {
        let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        run(Command::new(cargo).args(["generate-lockfile", "--offline", "--quiet"]).current_dir(&self.0))
    }
}

impl Default for Folder {
    fn default() -> Folder {
        Folder::new()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // What is left behind is in the temporary folder, which the system empties.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(command: &mut Command) -> Planted {
    output(command).map(|_| ())
}

fn output(command: &mut Command) -> Result<String, String> {
    // Inside a Git hook these would point at the real repository.
    for name in ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] {
        command.env_remove(name);
    }
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!("{command:?}: {}", String::from_utf8_lossy(&out.stderr)))
    }
}

fn read_into(folder: &Path, place: &str, all: &mut BTreeMap<String, Vec<u8>>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = format!("{place}{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            all.insert(name, fs::read_link(entry.path())?.to_string_lossy().into_owned().into_bytes());
        } else if !kind.is_dir() {
            all.insert(name, fs::read(entry.path())?);
        } else if name != ".git" {
            read_into(&entry.path(), &format!("{name}/"), all)?;
        }
    }
    Ok(())
}

fn take(from: &Path, to: &Path) -> io::Result<()> {
    if to.is_dir() {
        fs::remove_dir_all(to)?;
    } else if to.exists() {
        fs::remove_file(to)?;
    }
    if from.is_dir() {
        fs::create_dir_all(to)?;
        copy_into(from, to)
    } else if from.exists() {
        to.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::copy(from, to).map(|_| ())
    } else {
        Ok(())
    }
}

fn copy_into(from: &Path, to: &Path) -> io::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir(&target)?;
            copy_into(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
