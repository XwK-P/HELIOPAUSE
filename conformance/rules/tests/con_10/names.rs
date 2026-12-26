//! Real agencies, companies and programs in what the player can see.

use conformance_rules::{Cases, Folder, Planted};

use crate::entry::{EXTRA, Entry, plant};

/// Adds a file with an honest entry.
fn shown(folder: &Folder, name: &str, usage: &str, text: &str) -> Planted {
    folder.write(&format!("packs/base/extra/{name}"), text)?;
    folder.add(EXTRA, &Entry::ours(&format!("extra.{name}"), name, usage).text())
}

pub fn add(cases: &mut Cases) {
    refused(cases);
    allowed(cases);
}

fn refused(cases: &mut Cases) {
    const WORDS: &str = "packs/base/extra/words.toml";
    let names = ["NASA", "ESA", "JAXA", "Roscosmos", "SpaceX", "Boeing", "Lockheed Martin", "Blue Origin", "Soyuz", "Space Shuttle"];
    for name in names {
        cases.fault(&format!("{name} in a value"), &[WORDS], move |f| shown(f, "words.toml", "text", &format!("title = \"The {name} stand\"\n")));
    }
    for (place, text) in [
        ("with other capitals", "title = \"The Nasa stand\"\n"),
        ("in the possessive", "title = \"NASA's stand\"\n"),
        ("before a hyphen", "title = \"A NASA-built stand\"\n"),
        ("in a list", "lines = [\"The gate\", \"The NASA stand\"]\n"),
        ("in a table on one line", "gate = { width = 3, title = \"The NASA stand\" }\n"),
        ("in a table further down", "[stand.gate]\nwidth = 3\ntitle = \"The NASA stand\"\n"),
        ("in a text of several lines", "body = \"\"\"\nThe gate is open.\n# The NASA stand\n\"\"\"\n"),
        ("after a # that starts no comment", "title = \"Stand #1, NASA\"\n"),
        ("under a key that ends in source", "resource = \"The NASA stand\"\n"),
        ("beside a source that may name it", "source = \"NASA, page 3\"\ntitle = \"The NASA stand\"\n"),
    ] {
        cases.fault(&format!("a real name {place}"), &[WORDS], move |f| shown(f, "words.toml", "text", text));
    }
    for (name, usage) in [("words.txt", "text"), ("words.json", "text"), ("words.md", "text"), ("sign.toml", "content"), ("sign.svg", "icon")] {
        let text = if name.ends_with(".toml") { "title = \"The NASA stand\"\n" } else { "<b title=\"stand\">The NASA stand</b>\n" };
        cases.fault(&format!("a real name in {name}"), &[&format!("packs/base/extra/{name}")], move |f| shown(f, name, usage, text));
    }
    cases.fault("a real name in marketing", &["marketing/poster.txt"], |f| f.add("marketing/poster.txt", "As flown by NASA.\n"));
    cases.fault("a real name in a picture beside the code", &["crates/pump/assets/gauge.svg"], |f| {
        f.write("crates/pump/assets/gauge.svg", "<svg><text>NASA</text></svg>\n")
    });
    cases.fault("a real name in a text beside a citation that may hold it", &[WORDS], |f| {
        shown(f, "history.toml", "citation", "title = \"Flown by NASA, 5 May 1961\"\n")?;
        shown(f, "words.toml", "text", "title = \"The NASA stand\"\n")
    });
}

fn allowed(cases: &mut Cases) {
    for (place, text) in [
        ("a comment", "# NASA gives 0.3 for this valve.\ndrag = 0.3\n"),
        ("a comment at the end of a line", "drag = 0.3 # from NASA\n"),
        ("source", "drag = 0.3\nsource = \"NASA, page 3\"\n"),
        ("evidence", "drag = 0.3\nevidence = \"https://www.nasa.gov/valve, read by us\"\n"),
        ("reference", "drag = 0.3\nreference = \"NASA, page 3\"\n"),
        ("the source of a table further down", "[stand.gate]\nwidth = 3\nsource = \"Space Shuttle, ESA's copy\"\n"),
    ] {
        cases.honest(&format!("a real name in {place}"), move |f| shown(f, "valve.toml", "content", text));
    }
    for name in ["history.toml", "history.txt"] {
        cases.honest(&format!("a real name in {name}, a citation"), move |f| {
            shown(f, name, "citation", "title = \"Flown by NASA on 5 May 1961, a cousin of Soyuz\"\n")
        });
    }
    cases.honest("a real name as the source of an entry", |f| {
        plant(f, &Entry::thing().with("source", "https://www.nasa.gov/things").with("evidence", "Terms of NASA, page 3"))
    });
    cases.honest("a real name in a comment in code", |f| f.add("crates/pump/src/lib.rs", "// After NASA's tables.\n"));
    for (what, text) in [
        ("words that hold the letters of a name", "title = \"Mesa ridge, in the lee of a mesa. Vanasana.\"\n"),
        ("the planet Mercury", "title = \"Mercury\"\n"),
        ("places, people that units and lines are named after, and dates", "title = \"The Kármán line over Cape Canaveral, 20 July 1969\"\n"),
    ] {
        cases.honest(what, move |f| shown(f, "places.toml", "text", text));
    }
}
