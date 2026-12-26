//! Which files need an entry, which entry covers them, and files that may not be here at all.

use conformance_rules::{Cases, Folder, Planted};

use crate::entry::{EXTRA, Entry, LEDGER, PICTURE, PICTURE_BYTES, PICTURE_SHA256, THING, THING_SHA256, THING_TEXT, plant};

pub fn add(cases: &mut Cases) {
    without_entry(cases);
    patterns(cases);
    entries(cases);
    fingerprints(cases);
    pictures(cases);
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
        "crates/pump/tests/data/thing.txt",
        "crates/pump/benches/thing.txt",
        "crates/pump/examples/thing.json",
        "docs/tech/images/thing.svg",
        "oracles/thing.txt",
    ] {
        cases.honest(&format!("{path}, which needs no entry"), move |f| f.write(path, THING_TEXT));
    }
}

fn patterns(cases: &mut Cases) {
    let ours = |files: &str| Entry::ours("extra.more", files, "content");
    cases.fault("a pattern that matches nothing", &[EXTRA, "nothing/*.txt"], move |f| {
        plant(f, &Entry::thing())?;
        f.add(EXTRA, &ours("nothing/*.txt").text())
    });
    cases.fault("one pattern of two that matches nothing", &[EXTRA, "other.txt"], |f| {
        plant(f, &Entry::ours("extra.thing", "thing.txt", "content").with("files", &["thing.txt", "other.txt"]))
    });
    cases.fault("a file one folder deeper than a single star reaches", &["packs/base/extra/deep/thing.txt"], |f| {
        plant(f, &Entry::ours("extra.thing", "*.txt", "content"))?;
        f.write("packs/base/extra/deep/thing.txt", THING_TEXT)
    });
    cases.fault("an entry that reaches into the folder beside it", &[THING, "packs/base/other/licenses.toml"], move |f| {
        f.write(THING, THING_TEXT)?;
        f.write("packs/base/other/licenses.toml", &ours("../extra/thing.txt").text())
    });
    cases.fault("a file that two entries of one ledger claim", &[THING], move |f| {
        plant(f, &Entry::thing())?;
        f.add(EXTRA, &ours("*.txt").text())
    });
    cases.fault("a file that a ledger further up claims too", &[THING], move |f| {
        plant(f, &Entry::thing())?;
        f.add(LEDGER, &ours("extra/*.txt").text())
    });

    cases.honest("an entry for one file", |f| plant(f, &Entry::thing()));
    cases.honest("an entry in a folder above", |f| {
        f.write(THING, THING_TEXT)?;
        f.add(LEDGER, &Entry::thing().with("files", &["extra/thing.txt"]).text())
    });
    for (pattern, file) in [
        ("**", "images/a.txt"),
        ("**/*", "images/a.txt"),
        ("images/*", "images/a.txt"),
        ("images/**", "images/deep/a.txt"),
        ("*", "a.txt"),
        ("*.*", "a.txt"),
        ("rock.*", "rock.txt"),
        ("images/rock.*", "images/rock.txt"),
    ] {
        cases.fault(&format!("the pattern {pattern}, which takes in every kind of file"), &[EXTRA, "extra.more"], move |f| {
            f.write(&format!("packs/base/extra/{file}"), THING_TEXT)?;
            f.write(EXTRA, &ours(pattern).text())
        });
    }
    cases.fault("a pattern for every kind of file beside one that isn't", &[EXTRA, "extra.more"], move |f| {
        f.write(THING, THING_TEXT)?;
        f.write("packs/base/extra/images/a.txt", THING_TEXT)?;
        f.write(EXTRA, &ours("").with("files", &["thing.txt", "images/*"]).text())
    });
    cases.honest("one star for one kind of file", move |f| {
        f.write("packs/base/extra/images/a.txt", THING_TEXT)?;
        f.write(EXTRA, &ours("images/*.txt").text())
    });
    cases.honest("two stars that reach every folder below", move |f| {
        f.write("packs/base/extra/deep/deeper/thing.txt", THING_TEXT)?;
        f.write("packs/base/extra/deep/deeper/deepest/thing.txt", THING_TEXT)?;
        f.write(EXTRA, &ours("deep/**/*.txt").text())
    });
    for pattern in ["**/*.txt", "**/thing.txt"] {
        cases.honest(&format!("{pattern} for a file beside the ledger"), move |f| {
            f.write(THING, THING_TEXT)?;
            f.write(EXTRA, &ours(pattern).text())
        });
    }
    cases.honest("two stars in the middle that stand for no folder", move |f| {
        f.write("packs/base/extra/deep/thing.txt", THING_TEXT)?;
        f.write(EXTRA, &ours("deep/**/*.txt").text())
    });
    cases.fault("a file beside the ledger that two entries claim, one with two stars", &[THING], move |f| {
        plant(f, &Entry::thing())?;
        f.write("packs/base/extra/deep/other.txt", THING_TEXT)?;
        f.add(EXTRA, &ours("**/*.txt").text())
    });
    cases.honest("a file that one entry matches twice", |f| {
        plant(f, &Entry::ours("extra.thing", "thing.txt", "content").with("files", &["thing.txt", "*.txt"]))
    });
}

/// Entries by themselves, whatever they cover.
fn entries(cases: &mut Cases) {
    let other = |id: &str| Entry::ours(id, "other.txt", "content").text();
    cases.fault("an id used twice in one ledger", &["extra.thing", EXTRA], move |f| {
        plant(f, &Entry::thing())?;
        f.write("packs/base/extra/other.txt", THING_TEXT)?;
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
        f.write("packs/base/extra/other.txt", THING_TEXT)?;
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

/// Files of ours need a fingerprint too unless they are text, because nobody sees in a change what became of them.
fn pictures(cases: &mut Cases) {
    let mine = |name: &str| Entry::ours("extra.face", name, "icon");
    let picture = move |f: &Folder, bytes: &[u8], entry: Entry| {
        f.write_bytes(PICTURE, bytes)?;
        f.write(EXTRA, &entry.text())
    };
    cases.fault("a picture of ours without a fingerprint", &[PICTURE, EXTRA], move |f| picture(f, PICTURE_BYTES, mine("face.png")));
    cases.fault("a sound of ours without a fingerprint", &["packs/base/extra/hum.ogg", EXTRA], move |f| {
        f.write_bytes("packs/base/extra/hum.ogg", b"OggS\0\x02\xff\xfe\0")?;
        f.write(EXTRA, &mine("hum.ogg").text())
    });
    cases.fault("a picture and a text of ours in one entry without a fingerprint", &[PICTURE, EXTRA], move |f| {
        f.write(THING, THING_TEXT)?;
        picture(f, PICTURE_BYTES, mine("").with("files", &["thing.txt", "face.png"]))
    });
    let known = move || mine("face.png").with("sha256", PICTURE_SHA256);
    cases.fault("a picture of ours that changed", &[PICTURE, EXTRA], move |f| picture(f, b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\xff\xfd", known()));
    cases.honest("a picture of ours with its fingerprint", move |f| picture(f, PICTURE_BYTES, known()));
    cases.fault("a file of ours that is called a text and doesn't read as one", &[THING, EXTRA], |f| {
        f.write_bytes(THING, b"caf\xe9 and cr\xe8me\n")?;
        f.write(EXTRA, &Entry::ours("extra.thing", "thing.txt", "text").text())
    });
    for (name, usage, text) in [("mark.svg", "icon", "<svg><path d=\"M0 0h9v9z\"/></svg>\n"), ("rock.obj", "geometry", "v 0 0 0\nv 0 0 1\nv 0 1 0\nf 1 2 3\n")]
    {
        let path = format!("packs/base/extra/{name}");
        let same = path.clone();
        cases.honest(&format!("{name} of ours, which is text, without a fingerprint"), move |f| {
            f.write(&same, text)?;
            f.write(EXTRA, &Entry::ours("extra.mark", name, usage).text())
        });
        cases.fault(&format!("{name}, which isn't ours, without a fingerprint"), &[&path.clone(), EXTRA], move |f| {
            f.write(&path, text)?;
            f.write(EXTRA, &Entry::thing().with("files", &[name]).with("use", usage).without("sha256").text())
        });
    }
    cases.honest("a text of ours in other letters, without a fingerprint", |f| {
        plant(f, &Entry::ours("extra.thing", "thing.txt", "text"))?;
        f.write(THING, "Kármán line — 100 km, −40 °C, Ελλάδα, 宇宙\n")
    });
}

/// One entry for three files, two of them the same. The numbers below come from `sha256sum`.
fn several(cases: &mut Cases) {
    const RIGHT: &str = "a279bd9c8c6a6f366235527d91bd4e4394dae162571d676b65d9acdd47231068";
    let files = |f: &Folder| {
        f.write("packs/base/extra/a.txt", THING_TEXT)?;
        f.write("packs/base/extra/b.txt", "another small thing\n")?;
        f.write("packs/base/extra/deep/c.txt", THING_TEXT)
    };
    let entry = |sum: &str| Entry::thing().with("files", &["*.txt", "deep/*.txt"]).with("sha256", sum).text();
    cases.honest("three files that match their fingerprint", move |f| {
        files(f)?;
        f.write(EXTRA, &entry(RIGHT))
    });
    cases.honest("three files named one by one, not in order", move |f| {
        files(f)?;
        f.write(EXTRA, &Entry::thing().with("files", &["deep/c.txt", "b.txt", "a.txt"]).with("sha256", RIGHT).text())
    });
    cases.honest("a pattern that finds one file, which has its own fingerprint", |f| plant(f, &Entry::thing().with("files", &["*.txt"])));
    for (name, sum) in [
        ("the fingerprints without the paths", "10380be9d8c34fbfa4c7bb1dc5053f713801c6519d71ac757dfb149ae378a189"),
        ("the paths from the top of the repository", "31ed0697e3454c81b2cb9a2909082bfa9400359b4d7bf77d05066dbb9f890760"),
        ("the lines in another order", "4097e3f875ef96b6cbfaf4f187db3727b08df673b280348d2f4147035b877494"),
        ("no end of the last line", "d085eaa8e53d0650c49338a39f9d470fd38fccf30471797b9fba50474d205879"),
    ] {
        cases.fault(&format!("three files with a fingerprint made with {name}"), &[EXTRA, "extra.thing"], move |f| {
            files(f)?;
            f.write(EXTRA, &entry(sum))
        });
    }
    type Change = fn(&Folder) -> Planted;
    let changes: [(&str, Change); 4] = [
        ("one of them changed", |f| f.write("packs/base/extra/deep/c.txt", "one small Thing\n")),
        ("one of them renamed", |f| f.rename("packs/base/extra/b.txt", "packs/base/extra/d.txt")),
        ("a fourth beside them", |f| f.write("packs/base/extra/d.txt", THING_TEXT)),
        ("one of them gone", |f| f.remove("packs/base/extra/deep/c.txt")),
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
            f.write(EXTRA, &Entry::ours("extra.valve", name, "geometry").with("sha256", THING_SHA256).text())
        });
    }
    for path in ["docs/art/valve.blend", "tools/valve.blend", "crates/pump/tests/valve.blend", "valve.blend"] {
        cases.fault(&format!("a Blender file at {path}"), &[path], move |f| f.write(path, THING_TEXT));
    }
    for path in ["crates/pump/src/blend.rs", "docs/blender/README.md", "docs/valve.blend.md"] {
        cases.honest(&format!("{path}, which is no Blender file"), move |f| f.write(path, "// Mixes two colors.\n"));
    }
}
