//! Which files need an entry, which entry covers them, and files that may not be here at all.

use conformance_rules::{Cases, Folder};

use crate::entry::{EXTRA, Entry, LEDGER, THING, THING_TEXT, plant};

pub fn add(cases: &mut Cases) {
    without_entry(cases);
    patterns(cases);
    fingerprints(cases);
    blender(cases);
    cases.honest("nothing planted", |_| Ok(()));
}

fn without_entry(cases: &mut Cases) {
    for path in [
        "packs/base/parts/new.toml",
        "packs/base/notes.md",
        "packs/base/draw.py",
        "packs/base/seal.rs",
        "packs/base/tests/data.toml",
        "packs/base/NOTES",
        "packs/base/.notes",
        "packs/other/one.toml",
        "packs/base/scenarios/deep/swing.toml",
        "packs/base/licenses/terms.txt",
        "marketing/shot.txt",
        "crates/pump/assets/needle.svg",
        "crates/pump/assets/tests.svg",
        "crates/pump/src/face.ttf",
        "crates/pump/words.json",
        "crates/pump/NOTES",
    ] {
        cases.fault(&format!("{path} without an entry"), &[path], move |f| f.write(path, THING_TEXT));
    }
    for path in [
        "packs/base/families/README.md",
        "crates/pump/README.md",
        "crates/pump/SPEC.md",
        "crates/pump/draw.py",
        "crates/pump/src/glow.wgsl",
        "crates/pump/tests/data/thing.bin",
        "crates/pump/benches/thing.bin",
        "crates/pump/examples/thing.json",
        "docs/tech/images/thing.svg",
        "oracles/thing.bin",
    ] {
        cases.honest(&format!("{path}, which needs no entry"), move |f| f.write(path, THING_TEXT));
    }
}

fn patterns(cases: &mut Cases) {
    let ours = |files: &str| Entry::ours("extra.more", files, "content");
    cases.fault("a pattern that matches nothing", &[EXTRA, "nothing/*.bin"], move |f| {
        plant(f, &Entry::thing())?;
        f.add(EXTRA, &ours("nothing/*.bin").text())
    });
    cases.fault("one pattern of two that matches nothing", &[EXTRA, "other.bin"], |f| {
        plant(f, &Entry::thing().without("sha256").with("class", "ours").with("files", &["thing.bin", "other.bin"]))
    });
    cases.fault("a file one folder deeper than a single star reaches", &["packs/base/extra/deep/thing.bin"], |f| {
        plant(f, &Entry::ours("extra.thing", "*.bin", "content"))?;
        f.write("packs/base/extra/deep/thing.bin", THING_TEXT)
    });
    cases.fault("an entry that reaches into the folder beside it", &[THING, "packs/base/other/licenses.toml"], move |f| {
        f.write(THING, THING_TEXT)?;
        f.write("packs/base/other/licenses.toml", &ours("../extra/thing.bin").text())
    });
    cases.fault("a file that two entries of one ledger claim", &[THING], move |f| {
        plant(f, &Entry::thing())?;
        f.add(EXTRA, &ours("*.bin").text())
    });
    cases.fault("a file that a ledger further up claims too", &[THING], move |f| {
        plant(f, &Entry::thing())?;
        f.add(LEDGER, &ours("extra/**").text())
    });

    cases.honest("an entry for one file", |f| plant(f, &Entry::thing()));
    cases.honest("an entry in a folder above", |f| {
        f.write(THING, THING_TEXT)?;
        f.add(LEDGER, &Entry::thing().with("files", &["extra/thing.bin"]).text())
    });
    cases.honest("two stars that reach every folder", move |f| {
        f.write("packs/base/extra/deep/deeper/thing.bin", THING_TEXT)?;
        f.write("packs/base/extra/deep/thing.bin", THING_TEXT)?;
        f.write(EXTRA, &ours("deep/**").text())
    });
    cases.honest("two stars in the middle", move |f| {
        f.write("packs/base/extra/deep/deeper/thing.bin", THING_TEXT)?;
        f.write(EXTRA, &ours("deep/**/*.bin").text())
    });
    cases.honest("a file that one entry matches twice", |f| {
        plant(f, &Entry::thing().without("sha256").with("class", "ours").with("files", &["thing.bin", "*.bin"]))
    });
}

fn fingerprints(cases: &mut Cases) {
    let changed = |entry: Entry| {
        move |f: &Folder| {
            plant(f, &entry)?;
            f.write(THING, "one small Thing\n")
        }
    };
    let ours = || Entry::thing().with("license", "LicenseRef-Proprietary").with("class", "ours");
    let bought = || Entry::thing().with("class", "purchased");
    cases.fault("a file changed after its entry was written", &[THING, EXTRA], changed(Entry::thing()));
    cases.fault("a file of ours that no longer matches the fingerprint it has", &[THING, EXTRA], changed(ours()));
    cases.honest("a file of ours that matches the fingerprint it has", move |f| plant(f, &ours()));
    cases.honest("a file of ours that changed and has no fingerprint", changed(ours().without("sha256")));
    cases.honest("something we bought", move |f| plant(f, &bought()));
    for (name, entry) in [
        ("no fingerprint", Entry::thing().without("sha256")),
        ("no fingerprint, bought", bought().without("sha256")),
        ("no fingerprint, public domain", Entry::thing().without("sha256").with("class", "public-domain")),
        ("an empty fingerprint", Entry::thing().with("sha256", "")),
    ] {
        cases.fault(&format!("a file that isn't ours, with {name}"), &[THING, EXTRA], move |f| plant(f, &entry));
    }
}

fn blender(cases: &mut Cases) {
    for name in ["valve.blend", "valve.blend1", "VALVE.BLEND"] {
        let path = format!("packs/base/extra/{name}");
        cases.fault(&format!("{name} with an entry"), &[&path.clone()], move |f| {
            f.write(&path, THING_TEXT)?;
            f.write(EXTRA, &Entry::ours("extra.valve", name, "geometry").text())
        });
    }
    for path in ["docs/art/valve.blend", "tools/valve.blend", "crates/pump/tests/valve.blend", "valve.blend"] {
        cases.fault(&format!("a Blender file at {path}"), &[path], move |f| f.write(path, THING_TEXT));
    }
    for path in ["crates/pump/src/blend.rs", "docs/blender/README.md", "docs/valve.blend.md"] {
        cases.honest(&format!("{path}, which is no Blender file"), move |f| f.write(path, "// Mixes two colors.\n"));
    }
}
