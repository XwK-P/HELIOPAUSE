//! Known vulnerabilities, asked from a server of our own.

use conformance_rules::{Cases, Folder};
use serde_json::{Value, json};

use crate::server::{Advisory, Trouble, start};

const LIBRARIES: [(&str, &str); 6] = [("apple", "1.0.0"), ("fig", "0.3.0"), ("pear", "1.0.1"), ("pear", "2.0.0"), ("pear-tree", "1.0.1"), ("seed", "1.0.0")];

/// Only a `Cargo.lock` and a library of others that we patched, which the lock file lists without a source like our own
/// crates. Both stand between the libraries, so places in the file and in the question differ.
pub fn repository() -> Result<Folder, String> {
    let folder = Folder::new();
    let mut lock = String::from("version = 4\n");
    for (name, version) in LIBRARIES {
        lock += &format!(
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
             checksum = \"{}\"\n",
            "12ab".repeat(16)
        );
        if name == "fig" {
            lock += "\n[[package]]\nname = \"helio\"\nversion = \"0.1.0\"\ndependencies = [\n \"apple\",\n]\n";
        }
        if name == "pear-tree" {
            lock += "\n[[package]]\nname = \"plum\"\nversion = \"2.0.0\"\n";
        }
    }
    folder.write("Cargo.lock", &lock)?;
    folder.write("third_party/plum/Cargo.toml", "[package]\nname = \"plum\"\nversion = \"2.0.0\"\nedition = \"2021\"\nlicense = \"MIT\"\n")?;
    folder.write("third_party/plum/src/lib.rs", "")?;
    Ok(folder)
}

fn advisory(id: &'static str, library: &'static str, version: &'static str, more: Value) -> Advisory {
    Advisory { id, library, version, more }
}

fn withdrawn(id: &'static str, library: &'static str) -> Advisory {
    advisory(id, library, "1.0.1", json!({"withdrawn": "2026-11-20T10:00:00Z"}))
}

pub fn add(cases: &mut Cases) {
    let ask = |cases: &mut Cases, known: Vec<Advisory>, trouble| cases.use_command(&["advisories", "--from", &start(known, trouble)]);
    let real = |id, library, version| advisory(id, library, version, Value::Null);

    for (name, library, version) in [
        ("the first library", "apple", "1.0.0"),
        ("a library after a crate of ours", "pear-tree", "1.0.1"),
        ("the last library", "seed", "1.0.0"),
        ("the older of two versions", "pear", "1.0.1"),
        ("the newer of two versions", "pear", "2.0.0"),
        ("a library we patched", "plum", "2.0.0"),
    ] {
        ask(cases, vec![real("RUSTSEC-2026-0101", library, version)], Trouble::None);
        cases.fault(&format!("a known vulnerability in {name}"), &[library], |_| Ok(()));
    }
    ask(cases, vec![withdrawn("RUSTSEC-2026-0102", "pear"), real("RUSTSEC-2026-0103", "pear", "1.0.1")], Trouble::None);
    cases.fault("a vulnerability after one that was withdrawn", &["pear"], |_| Ok(()));
    let unkept = json!({"informational": "unmaintained"});
    ask(cases, vec![advisory("RUSTSEC-2026-0104", "fig", "0.3.0", unkept.clone()), real("RUSTSEC-2026-0105", "seed", "1.0.0")], Trouble::None);
    cases.fault("a vulnerability beside a notice about another library", &["seed"], |_| Ok(()));

    ask(cases, Vec::new(), Trouble::None);
    cases.honest("nothing known", |_| Ok(()));
    ask(cases, vec![real("RUSTSEC-2026-0106", "pear", "1.0.0"), real("RUSTSEC-2026-0107", "plum", "1.0.0")], Trouble::None);
    cases.honest("vulnerabilities in what we don't use", |_| Ok(()));
    ask(cases, vec![real("RUSTSEC-2026-0111", "plum", "1.9.0")], Trouble::None);
    cases.honest("a vulnerability in another version of a library we patched", |_| Ok(()));
    ask(cases, vec![real("RUSTSEC-2026-0112", "helio", "0.1.0")], Trouble::None);
    cases.honest("a vulnerability in a library that has the name of a crate of ours", |_| Ok(()));
    ask(cases, vec![withdrawn("RUSTSEC-2026-0108", "pear")], Trouble::None);
    cases.honest("one that was withdrawn", |_| Ok(()));
    ask(cases, vec![advisory("RUSTSEC-2026-0109", "fig", "0.3.0", unkept)], Trouble::None);
    cases.honest("a notice that nobody keeps the library up", |_| Ok(()));

    // Nothing has this port open, and only the system could take it.
    cases.use_command(&["advisories", "--from", "http://127.0.0.1:1"]);
    cases.unjudged("a server that can't be reached", |_| Ok(()));
    for (name, trouble) in [
        ("a server that fails", Trouble::AllFail),
        ("a server that names a vulnerability and can't show its page", Trouble::PagesFail),
        ("an answer that leaves the libraries out", Trouble::SaysNothing),
        ("an answer that isn't from the server", Trouble::NotJson),
    ] {
        ask(cases, vec![real("RUSTSEC-2026-0110", "pear", "1.0.1")], trouble);
        cases.unjudged(name, |_| Ok(()));
    }
}
