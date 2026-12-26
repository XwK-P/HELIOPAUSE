//! Reference data too large for Git: downloaded by name, and trusted only if the checksum is right.
//!
//! A `fetch.toml` in `oracles/` or `corpus/` lists files. Each is kept in a folder `data/` beside it, which Git ignores, and once
//! more in a store outside the repository, for the next clean clone.
//!
//! ```toml
//! [[file]]
//! name   = "de440.bsp"
//! from   = ["https://naif.jpl.nasa.gov/pub/naif/.../de440.bsp", "release:oracles-1/de440.bsp"]  # tried in order
//! sha256 = "..."
//! bytes  = 119799808
//! ```
//!
//! `release:<tag>/<file>` is a file attached to a release of our own repository.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Stdio};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::files;
use crate::store::{self, Store};

const PLACES: [&str; 2] = ["oracles", "corpus"];
const REPOSITORY: &str = "XwK-P/HELIOPAUSE";
/// Marks a file attached to a release of ours, as `release:<tag>/<file>`.
const RELEASE: &str = "release:";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wanted {
    /// The file's name in `data/`.
    name: String,
    /// Addresses to try in order.
    from: Vec<String>,
    sha256: String,
    bytes: u64,
}

struct Placed {
    list: String,
    wanted: Wanted,
}

impl Placed {
    fn path(&self) -> String {
        format!("{}data/{}", self.list.trim_end_matches("fetch.toml"), self.wanted.name)
    }
}

/// Brings every file that isn't here yet, in the lists below `only` or in all.
pub fn run(only: Option<&str>) -> bool {
    let all = match read() {
        Ok((all, problems)) if problems.is_empty() => all,
        Ok((_, problems)) => return crate::report(&problems),
        Err(e) => return crate::report(&[e]),
    };
    let wanted: Vec<&Placed> = all.iter().filter(|p| only.is_none_or(|top| Path::new(&p.list).starts_with(top.trim_start_matches("./")))).collect();
    if let Some(top) = only.filter(|_| wanted.is_empty()) {
        return crate::report(&[format!("{top}: no fetch.toml here or below")]);
    }
    let store = match Store::open() {
        Ok(store) => store,
        Err(e) => return crate::report(&[e]),
    };
    store.sweep();
    wanted.iter().filter_map(|p| Path::new(&p.list).parent()).for_each(|beside| store::sweep(&beside.join("data")));
    let failed = wanted.into_iter().filter(|p| !fetch(p, &store)).count();
    failed == 0
}

/// Whether the lists themselves can be trusted.
pub fn check() -> Vec<String> {
    read().map_or_else(|e| vec![e], |(_, problems)| problems)
}

fn read() -> Result<(Vec<Placed>, Vec<String>), String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct List {
        file: Vec<Wanted>,
    }
    let (mut all, mut problems) = (Vec::new(), Vec::new());
    for top in PLACES {
        let lists = files::below(top).map_err(|e| format!("{top}: {e}"))?;
        let (lists, others): (Vec<_>, Vec<_>) = lists.into_iter().partition(|p| p.ends_with("/fetch.toml"));
        for list in lists {
            let read: List = toml::from_str(&files::read(&list)?).map_err(|e| format!("{list}: {e}"))?;
            problems.extend(read.file.iter().flat_map(|w| faults(w).into_iter().map(|f| format!("{list}: {}: {f}", w.name))));
            all.extend(read.file.into_iter().map(|wanted| Placed { list: list.clone(), wanted }));
        }
        // Git ignores these folders, so nobody else would have the file.
        let strays = others.iter().filter(|p| p.contains("/data/") && !p.ends_with(".part") && !all.iter().any(|a: &Placed| a.path() == **p));
        problems.extend(strays.map(|p| format!("{p}: is in no fetch.toml. Add it there, or delete it")));
    }
    Ok((all, problems))
}

fn faults(w: &Wanted) -> Vec<&'static str> {
    let mut found = Vec::new();
    if w.name.is_empty() || w.name.starts_with('.') || w.name.contains(['/', '\\', ':']) {
        found.push("name is a plain file name");
    }
    if w.sha256.len() != 64 || !w.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        found.push("sha256 is 64 small hexadecimal digits");
    }
    let release = |a: &str| a.strip_prefix(RELEASE).and_then(|r| r.split_once('/')).is_some_and(|(tag, file)| !tag.is_empty() && !file.is_empty());
    if w.from.is_empty() || !w.from.iter().all(|a| a.starts_with("https://") || release(a)) {
        found.push("from lists https addresses or release:<tag>/<file>");
    }
    found
}

fn fetch(placed: &Placed, store: &Store) -> bool {
    let (w, path) = (&placed.wanted, placed.path());
    if right(Path::new(&path), w).is_ok() {
        println!("have  {path}");
        store.keep(&path, &w.sha256, |kept| right(kept, w).is_ok());
        return true;
    }
    if let Some(folder) = Path::new(&path).parent()
        && let Err(e) = fs::create_dir_all(folder)
    {
        return crate::report(&[format!("{path}: {e}")]);
    }
    // Under its own name a file is always whole and right.
    let part = store::aside(Path::new(&path));
    let place = |came: Result<(), String>| {
        let done = came.and_then(|()| right(&part, w)).and_then(|()| fs::rename(&part, &path).map_err(|e| e.to_string()));
        let _ = fs::remove_file(&part);
        done
    };
    let mut problems = Vec::new();
    if let Some(kept) = store.holds(&w.sha256) {
        match place(store::copy(&kept, &part).map_err(|e| e.to_string())) {
            Ok(()) => {
                println!("kept  {path}, from {}", kept.display());
                return true;
            }
            // Only a wrong file leaves the store. A full disk or a wrong list says nothing against it.
            Err(_) if fingerprint(&kept).is_ok_and(|(_, sum)| sum != w.sha256) => {
                println!("note  {}: is spoiled. So {path} is fetched again", kept.display());
                let _ = fs::remove_file(&kept);
            }
            Err(e) => problems.push(format!("{path}: from {}: {e}", kept.display())),
        }
    }
    for address in &w.from {
        match place(download(address, &part.to_string_lossy())) {
            Ok(()) => {
                // One dead address out of two shows nowhere else.
                problems.iter().for_each(|p| println!("note  {p}"));
                println!("got   {path}, {:.1} MB", w.bytes as f64 / 1e6);
                store.keep(&path, &w.sha256, |kept| right(kept, w).is_ok());
                return true;
            }
            Err(e) => problems.push(format!("{path}: {address}: {e}")),
        }
    }
    crate::report(&problems)
}

fn right(path: &Path, w: &Wanted) -> Result<(), String> {
    let (length, sum) = fingerprint(path).map_err(|e| e.to_string())?;
    if length != w.bytes {
        return Err(format!("{length} bytes instead of {}", w.bytes));
    }
    if sum == w.sha256 { Ok(()) } else { Err(format!("its SHA-256 is {sum} instead of {}", w.sha256)) }
}

/// The length and the SHA-256 of a file.
fn fingerprint(path: &Path) -> io::Result<(u64, String)> {
    let mut file = File::open(path)?;
    let (mut hash, mut block, mut length) = (Sha256::new(), vec![0; 1 << 20], 0);
    loop {
        match file.read(&mut block) {
            Ok(0) => return Ok((length, crate::hex(&hash.finalize()))),
            Ok(n) => {
                hash.update(&block[..n]);
                length += n as u64;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

fn download(address: &str, to: &str) -> Result<(), String> {
    if let Some((tag, name)) = address.strip_prefix(RELEASE).and_then(|r| r.split_once('/')) {
        return attachment(tag, name, to);
    }
    let words = ["--silent", "--show-error", "--fail", "--location", "--retry", "3", "--speed-limit", "1000", "--speed-time", "60", "--output", to, address];
    said(Command::new("curl").args(words).stdout(Stdio::null()), "curl")
}

/// Attachments come through GitHub's own tool, which is signed in, so it works for a private repository too.
fn attachment(tag: &str, name: &str, to: &str) -> Result<(), String> {
    let query = format!(".assets[] | select(.name == {}) | .id", serde_json::Value::from(name));
    let out = Command::new("gh").args(["api", &format!("repos/{REPOSITORY}/releases/tags/{tag}"), "--jq", &query]).output().map_err(|e| format!("gh: {e}"))?;
    let id = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !out.status.success() || id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("no such attachment. {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let file = File::create(to).map_err(|e| e.to_string())?;
    let words = ["api", &format!("repos/{REPOSITORY}/releases/assets/{id}"), "--header", "Accept: application/octet-stream"];
    said(Command::new("gh").args(words).stdout(file), "gh")
}

fn said(command: &mut Command, name: &str) -> Result<(), String> {
    let out = command.stderr(Stdio::piped()).spawn().and_then(std::process::Child::wait_with_output).map_err(|e| format!("{name}: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()) }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn wanted(from: &str) -> Wanted {
        Wanted { name: "a.txt".into(), from: vec![from.into()], sha256: crate::fingerprint(b"right"), bytes: 5 }
    }

    #[test]
    fn a_list_names_plain_files_safe_addresses_and_whole_checksums() {
        assert!(faults(&wanted("https://example.org/a.txt")).is_empty());
        assert!(faults(&wanted("release:oracles-1/a.txt")).is_empty());
        for from in ["http://example.org/a.txt", "release:oracles-1", "/etc/passwd"] {
            assert_eq!(faults(&wanted(from)).len(), 1, "{from}");
        }
        assert_eq!(faults(&Wanted { name: "../a".into(), sha256: "AB".into(), ..wanted("https://x") }).len(), 2);
    }

    #[test]
    fn only_the_right_file_takes_its_name() {
        let folder = std::env::temp_dir().join(format!("xtask-fetch-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let at = |name: &str| format!("{}/{name}", folder.display());
        for (source, text, arrives) in [("good", "right", true), ("bad", "wrong", false), ("long", "right!", false)] {
            fs::write(at(source), text).unwrap();
            let placed = Placed { list: at(&format!("{source}-list/fetch.toml")), wanted: wanted(&format!("file://{}", at(source))) };
            let store = Store::at(&folder.join(format!("{source}-store")));
            assert_eq!(fetch(&placed, &store), arrives, "{source}");
            assert_eq!(Path::new(&placed.path()).exists(), arrives, "{source}");
            let parts = fs::read_dir(Path::new(&placed.path()).parent().unwrap()).unwrap().filter(|f| f.as_ref().unwrap().file_name() != "a.txt");
            assert_eq!(parts.count(), 0, "{source}");
            assert_eq!(fetch(&placed, &store), arrives, "{source} again");
            assert_eq!(store.holds(&placed.wanted.sha256).is_some(), arrives, "{source} in the store");
        }
        fs::remove_dir_all(&folder).unwrap();
    }

    /// Some clones, one store and one address that has the file or not.
    struct Desk {
        folder: PathBuf,
        store: Store,
        kept: PathBuf,
    }

    impl Desk {
        fn new(name: &str) -> Desk {
            let folder = std::env::temp_dir().join(format!("xtask-store-{name}-{}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            Desk { store: Store::at(&folder.join("store")), kept: folder.join("store").join(crate::fingerprint(b"right")), folder }
        }

        fn publish(&self, there: bool) {
            let source = self.folder.join("source");
            if there { fs::write(source, "right").unwrap() } else { fs::remove_file(source).unwrap() }
        }

        fn clone(&self, name: &str) -> Placed {
            let source = format!("file://{}/source", self.folder.display());
            Placed { list: format!("{}/{name}/fetch.toml", self.folder.display()), wanted: wanted(&source) }
        }

        fn holds_the_right_one(&self) -> bool {
            fs::read(&self.kept).is_ok_and(|text| text == b"right")
        }
    }

    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn a_file_fetched_once_needs_no_address() {
        let desk = Desk::new("once");
        desk.publish(true);
        assert!(fetch(&desk.clone("first"), &desk.store));
        desk.publish(false);
        assert!(fetch(&desk.clone("second"), &desk.store));
        assert_eq!(fs::read(desk.clone("second").path()).unwrap(), b"right");
        // What a clone has already is kept too, also in place of one that was spoiled.
        for left in [None, Some(""), Some("wrong")] {
            fs::remove_file(&desk.kept).unwrap();
            left.iter().for_each(|text| fs::write(&desk.kept, text).unwrap());
            assert!(fetch(&desk.clone("second"), &desk.store) && desk.holds_the_right_one());
        }
    }

    #[test]
    fn a_spoiled_file_never_passes_and_only_a_spoiled_one_leaves_the_store() {
        let desk = Desk::new("spoiled");
        desk.publish(true);
        assert!(fetch(&desk.clone("first"), &desk.store));
        desk.publish(false);
        // A wrong list, and a clone that has no place for the file.
        let mut wrong = desk.clone("second");
        wrong.wanted.bytes = 6;
        fs::create_dir_all(desk.clone("third").path()).unwrap();
        assert!(!fetch(&wrong, &desk.store) && !fetch(&desk.clone("third"), &desk.store) && desk.holds_the_right_one());
        for spoiled in ["wrong", "short", ""] {
            fs::write(&desk.kept, spoiled).unwrap();
            assert!(!fetch(&desk.clone("fourth"), &desk.store) && !Path::new(&desk.clone("fourth").path()).exists(), "{spoiled}");
        }
        fs::write(&desk.kept, "wrong").unwrap();
        desk.publish(true);
        assert!(fetch(&desk.clone("fourth"), &desk.store) && desk.holds_the_right_one());
    }

    #[test]
    fn a_store_that_cannot_be_written_costs_only_the_next_download() {
        let desk = Desk::new("closed");
        desk.publish(true);
        assert!(fetch(&desk.clone("first"), &Store::at(&desk.folder.join("source"))));
    }
}
