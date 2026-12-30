//! AUD-28: no recording of an engine is played, because there is none.

use std::path::{Path, PathBuf};

use conformance_register::report;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file in a folder and the folders below it.
fn files(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).expect("the folder can be read").map(|entry| entry.expect("the folder can be read").path());
    entries.flat_map(|path| if path.is_dir() { files(&path) } else { vec![path] }).collect()
}

fn text(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).expect("the file can be read")).into_owned()
}

fn ends_in(path: &Path, endings: &[&str]) -> bool {
    path.extension().is_some_and(|ending| endings.iter().any(|e| ending.eq_ignore_ascii_case(e)))
}

/// Ways for a program to take in a file, while it is built or while it runs.
const TAKES_IN: [&str; 7] = ["include_bytes!", "include_str!", "include!", "std::fs", "File::", "OpenOptions", "OUT_DIR"];

#[test]
fn the_synthesizer_has_no_recording() {
    // Its own tests and examples may write and read sounds.
    let own = files(&root().join("crates/helio-audio/src"));
    let others: Vec<&PathBuf> = own.iter().filter(|path| !ends_in(path, &["rs"])).collect();
    println!("beside the source: {others:?}");
    let ways = own.iter().flat_map(|path| TAKES_IN.map(|way| (path, way, text(path).matches(way).count())));
    let taken: Vec<_> = ways.filter(|(.., count)| *count != 0).collect(); // not a limit: leaves out what isn't there
    println!("taken in: {taken:?}");
    report("AUD-28", "files among the synthesizer's source that hold no code", others.len() as f64);
    report("AUD-28", "places where the synthesizer takes in a file", taken.iter().map(|(.., count)| *count as f64).sum());
}

/// What says in the name of a sound that it is one of an engine or its exhaust, also as a part of a word.
const ENGINE: [&str; 17] = [
    "engine",
    "rocket",
    "roar",
    "crackle",
    "plume",
    "exhaust",
    "thruster",
    "motor",
    "booster",
    "nozzle",
    "turbine",
    "turbopump",
    "ignition",
    "liftoff",
    "launch",
    "firing",
    "afterburner",
];

fn names_an_engine(text: &str) -> bool {
    ENGINE.iter().any(|word| text.to_lowercase().contains(word))
}

#[test]
fn the_manifest_has_no_sound_of_an_engine() {
    let shipped: Vec<PathBuf> = ["packs", "crates"].into_iter().flat_map(|folder| files(&root().join(folder))).collect();
    let sounds = ["wav", "flac", "ogg", "oga", "opus", "mp3", "m4a", "aac", "aif", "aiff", "caf", "au", "raw", "pcm"];
    let mut found = Vec::new();
    for ledger in shipped.iter().filter(|path| path.file_name().is_some_and(|name| name == "licenses.toml")) {
        let entries: toml::Table = text(ledger).parse().expect("the ledger is TOML");
        // not a limit: a ledger may be without assets
        for asset in entries.get("asset").and_then(|assets| assets.as_array()).into_iter().flatten() {
            // not a limit: an asset may be without this line
            let word = |key: &str| asset.get(key).map(ToString::to_string).unwrap_or_default();
            let is_sound = word("use").contains("sound-effect") || sounds.iter().any(|ending| word("files").to_lowercase().contains(&format!(".{ending}")));
            if is_sound && ["id", "files", "source"].iter().any(|key| names_an_engine(&word(key))) {
                found.push(word("id"));
            }
        }
    }
    println!("in the manifest: {found:?}");
    report("AUD-28", "sounds of an engine in the manifest", found.len() as f64);
    let named =
        shipped.iter().filter(|path| ends_in(path, &sounds) && names_an_engine(&path.strip_prefix(root()).expect("it is below the root").to_string_lossy()));
    let named: Vec<&PathBuf> = named.collect();
    println!("among the files: {named:?}");
    report("AUD-28", "recordings that are named after an engine among what ships", named.len() as f64);
}
