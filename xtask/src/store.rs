//! What was fetched once, kept outside the repository under its checksum. So a clean clone on a machine that was online
//! once needs no connection for it, and an outage where a file was published blocks nobody.
//!
//! Nothing here is trusted: whoever takes a file from the store checks it like a download.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Another place for the store. The merge job gives it an empty one once a day, to see that every file can still be fetched.
const ELSEWHERE: &str = "HELIO_STORE";
/// Below the home folder of whoever runs us. It may be deleted at any time.
const USUAL: &str = ".cache/heliopause/fetched";
/// A copy that isn't finished. A run that was stopped leaves one behind.
const PART: &str = ".part";
const LEFT_BEHIND: Duration = Duration::from_hours(24);

/// None for a machine without a place for it.
pub struct Store(Option<PathBuf>);

impl Store {
    pub fn open() -> Result<Store, String> {
        Store::choose(std::env::var_os(ELSEWHERE), std::env::home_dir())
    }

    fn choose(given: Option<OsString>, home: Option<PathBuf>) -> Result<Store, String> {
        match given.map(PathBuf::from) {
            // One below the folder we are started in would end up in a repository. An empty one is a mistake of a script.
            Some(folder) if !folder.is_absolute() => Err(format!("{ELSEWHERE}: \"{}\" is no whole path", folder.display())),
            Some(folder) => Ok(Store(Some(folder))),
            None => Ok(Store(home.filter(|home| home.is_absolute()).map(|home| home.join(USUAL)))),
        }
    }

    /// Where a file of this checksum lies, if it does.
    pub fn holds(&self, sha256: &str) -> Option<PathBuf> {
        self.0.as_ref().map(|folder| folder.join(sha256)).filter(|kept| kept.exists())
    }

    pub fn sweep(&self) {
        self.0.iter().for_each(|folder| sweep(folder));
    }

    /// Keeps a copy, if there is none. Without one we only fetch again next time, so a full disk is no failure.
    pub fn keep(&self, file: &str, sha256: &str, bytes: u64) {
        let Some(folder) = &self.0 else { return };
        // The length tells one that a power cut left empty. Whoever takes it judges the rest.
        let whole = |kept: PathBuf| fs::metadata(kept).is_ok_and(|m| m.is_file() && m.len() == bytes);
        if self.holds(sha256).is_some_and(whole) {
            return;
        }
        if let Err(e) = put(Path::new(file), folder, sha256) {
            println!("note  {}: {e}. So {file} isn't kept for the next clean clone", folder.display());
        }
    }
}

/// Under its checksum a file is always whole, also while another run looks for it.
fn put(file: &Path, folder: &Path, sha256: &str) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let (kept, part) = (folder.join(sha256), aside(&folder.join(sha256)));
    let done = copy(file, &part).and_then(|()| fs::rename(&part, kept));
    if done.is_err() {
        let _ = fs::remove_file(&part);
    }
    done
}

/// Deletes what stopped runs left behind, and nobody else's files. A run that still copies is younger.
pub fn sweep(folder: &Path) {
    let old = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).is_ok_and(|then| then.elapsed().is_ok_and(|age| age > LEFT_BEHIND));
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.file_name().and_then(OsStr::to_str).is_some_and(is_aside) && old(&path) {
            let _ = fs::remove_file(path);
        }
    }
}

/// The name of a file until it is finished. No other run has the same one, also not one in another container.
pub fn aside(path: &Path) -> PathBuf {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{}-{now}{PART}", std::process::id()));
    PathBuf::from(name)
}

fn is_aside(name: &str) -> bool {
    let number = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    let run = name.strip_suffix(PART).and_then(|rest| rest.rsplit_once('.')).and_then(|(_, run)| run.split_once('-'));
    run.is_some_and(|(process, time)| number(process) && number(time))
}

/// The bytes alone, not who may write them, and all of them on the disk before the file gets its name.
pub fn copy(from: &Path, to: &Path) -> io::Result<()> {
    let mut to = File::create(to)?;
    io::copy(&mut File::open(from)?, &mut to)?;
    to.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Store {
        pub fn at(folder: &Path) -> Store {
            Store(Some(folder.to_owned()))
        }
    }

    #[test]
    fn the_store_lies_at_home_or_where_it_is_told_and_never_in_a_repository() {
        let home = std::env::temp_dir();
        let chosen = |given: Option<&str>, home: Option<&Path>| Store::choose(given.map(OsString::from), home.map(Path::to_owned)).map(|store| store.0);
        assert_eq!(chosen(None, Some(&home)), Ok(Some(home.join(USUAL))));
        assert_eq!(chosen(home.to_str(), None), Ok(Some(home.clone())));
        assert_eq!(chosen(None, None), Ok(None));
        for wrong in ["", ".", "store", "~/store"] {
            assert!(chosen(Some(wrong), Some(&home)).is_err(), "{wrong}");
        }
    }

    #[test]
    fn only_what_a_stopped_run_left_behind_is_swept_away() {
        let folder = std::env::temp_dir().join(format!("xtask-sweep-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let long_ago = SystemTime::now() - 2 * LEFT_BEHIND;
        let (old, young) = (aside(&folder.join("a")), aside(&folder.join("b")));
        let others = ["c", "film.mkv.part", "7-7.part", "a.7-x.part", "a.part"].map(|name| folder.join(name));
        for file in others.iter().chain([&old, &young]) {
            fs::write(file, "x").unwrap();
        }
        for file in others.iter().chain([&old]) {
            File::options().write(true).open(file).unwrap().set_modified(long_ago).unwrap();
        }
        Store::at(&folder).sweep();
        assert!(!old.exists() && young.exists() && others.iter().all(|file| file.exists()));
        fs::remove_dir_all(&folder).unwrap();
    }
}
