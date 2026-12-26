//! Which files need an entry, which entry covers them, and files that may not be here at all.

use conformance_rules::{Cases, Folder, Planted};

use crate::entry::{EXTRA, Entry, LEDGER, THING, THING_TEXT, plant};

pub fn add(cases: &mut Cases) {
    without_entry(cases);
    patterns(cases);
    entries(cases);
    fingerprints(cases);
    several(cases);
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
        // In order otherwise, so that the missing entry is all there is to find.
        let text = if path.ends_with(".toml") { "size = 3\n" } else { "3\n" };
        cases.fault(&format!("{path} without an entry"), &[path], move |f| f.write(path, text));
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
        plant(f, &Entry::ours("extra.thing", "thing.bin", "content").with("files", &["thing.bin", "other.bin"]))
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
        plant(f, &Entry::ours("extra.thing", "thing.bin", "content").with("files", &["thing.bin", "*.bin"]))
    });
}

/// Entries by themselves, whatever they cover.
fn entries(cases: &mut Cases) {
    let other = |id: &str| Entry::ours(id, "other.bin", "content").text();
    cases.fault("an id used twice in one ledger", &["extra.thing", EXTRA], move |f| {
        plant(f, &Entry::thing())?;
        f.write("packs/base/extra/other.bin", THING_TEXT)?;
        f.add(EXTRA, &other("extra.thing"))
    });
    cases.fault("an id used twice in one pack", &["valve.families", EXTRA, LEDGER], |f| plant(f, &Entry::thing().with("id", "valve.families")));
    for (id, ledger) in
        [("poster", "marketing/licenses.toml"), ("gauge", "crates/pump/assets/licenses.toml"), ("tool.noise", "packs/base/licenses/licenses.toml")]
    {
        cases.fault(&format!("the id {id} of {ledger} used again"), &[id, EXTRA, ledger], move |f| plant(f, &Entry::thing().with("id", id)));
    }
    cases.honest("an id that starts like another", move |f| {
        plant(f, &Entry::thing())?;
        f.write("packs/base/extra/other.bin", THING_TEXT)?;
        f.add(EXTRA, &other("extra.thing.2"))
    });
    for (name, entry) in [
        ("no files, for content", Entry::ours("extra.more", "", "content").without("files")),
        ("an empty list of files", Entry::ours("extra.more", "", "content").with("files", &[])),
        ("no files, for a voice", Entry::generated("voice").with("id", "extra.more").without("files")),
    ] {
        cases.fault(&format!("an entry with {name}"), &["extra.more", EXTRA], move |f| {
            plant(f, &Entry::thing())?;
            f.add(EXTRA, &entry.text())
        });
    }
}

fn fingerprints(cases: &mut Cases) {
    let changed = |entry: Entry| {
        move |f: &Folder| {
            plant(f, &entry)?;
            f.write(THING, "one small Thing\n")
        }
    };
    let ours = || Entry::thing().with("license", "CC-BY-SA-4.0").with("class", "ours");
    cases.fault("a file changed after its entry was written", &[THING, EXTRA], changed(Entry::thing()));
    cases.fault("a file of ours that no longer matches the fingerprint it has", &[THING, EXTRA], changed(ours()));
    cases.honest("a file of ours that matches the fingerprint it has", move |f| plant(f, &ours()));
    cases.honest("a file of ours that changed and has no fingerprint", changed(ours().without("sha256")));
    cases.honest("something we bought", |f| plant(f, &Entry::bought()));
    for (name, entry) in [
        ("no fingerprint", Entry::thing().without("sha256")),
        ("no fingerprint, bought", Entry::bought().without("sha256")),
        ("no fingerprint, public domain", Entry::free().without("sha256")),
        ("an empty fingerprint", Entry::thing().with("sha256", "")),
    ] {
        cases.fault(&format!("a file that isn't ours, with {name}"), &[THING, EXTRA], move |f| plant(f, &entry));
    }
}

/// One entry for three files, two of them the same. The numbers below come from `sha256sum`.
fn several(cases: &mut Cases) {
    const RIGHT: &str = "4c3b7d6fb64061318a5f9beb039d09064c7eaa54cb7b61059eee1746d100f6f6";
    let files = |f: &Folder| {
        f.write("packs/base/extra/a.bin", THING_TEXT)?;
        f.write("packs/base/extra/b.bin", "another small thing\n")?;
        f.write("packs/base/extra/deep/c.bin", THING_TEXT)
    };
    let entry = |sum: &str| Entry::thing().with("files", &["*.bin", "deep/*.bin"]).with("sha256", sum).text();
    cases.honest("three files that match their fingerprint", move |f| {
        files(f)?;
        f.write(EXTRA, &entry(RIGHT))
    });
    cases.honest("three files named one by one, not in order", move |f| {
        files(f)?;
        f.write(EXTRA, &Entry::thing().with("files", &["deep/c.bin", "b.bin", "a.bin"]).with("sha256", RIGHT).text())
    });
    cases.honest("a pattern that finds one file, which has its own fingerprint", |f| plant(f, &Entry::thing().with("files", &["*.bin"])));
    for (name, sum) in [
        ("the fingerprints without the paths", "10380be9d8c34fbfa4c7bb1dc5053f713801c6519d71ac757dfb149ae378a189"),
        ("the paths from the top of the repository", "fc0d986fff48d49a069fb32b55a6a7e59cea759fdbd5c229ca29856432d8bfe3"),
        ("the lines in another order", "6dd93149d46e4eeb8b16d93efb3169f0f3b851582368f1f4dbfe409a93437265"),
        ("no end of the last line", "b573d610e3a39f8eded1a119d51a596f892c1cd8c392c5e1cbab7f7f1b3cc17b"),
    ] {
        cases.fault(&format!("three files with a fingerprint made with {name}"), &[EXTRA, "extra.thing"], move |f| {
            files(f)?;
            f.write(EXTRA, &entry(sum))
        });
    }
    type Change = fn(&Folder) -> Planted;
    let changes: [(&str, Change); 4] = [
        ("one of them changed", |f| f.write("packs/base/extra/deep/c.bin", "one small Thing\n")),
        ("one of them renamed", |f| f.rename("packs/base/extra/b.bin", "packs/base/extra/d.bin")),
        ("a fourth beside them", |f| f.write("packs/base/extra/d.bin", THING_TEXT)),
        ("one of them gone", |f| f.remove("packs/base/extra/deep/c.bin")),
    ];
    for (name, change) in changes {
        cases.fault(&format!("three files, and since then {name}"), &[EXTRA, "extra.thing", "packs/base/extra/"], move |f| {
            files(f)?;
            f.write(EXTRA, &entry(RIGHT))?;
            change(f)
        });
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
