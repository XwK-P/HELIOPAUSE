//! Real agencies, companies and programs in what the player can see.

use conformance_rules::{Cases, Folder, Planted};

use crate::entry::{EXTRA, Entry, plant};

const SIGN: &str = "<svg><text>The NASA stand</text></svg>\n";
const SIGN_SHA256: &str = "2e6d80c6376b0103dfd2dc418999a1b7c76befa722bbbf9f60383235741f3f53";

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
        ("without capitals", "title = \"the nasa stand\"\n"),
        ("in a key", "nasa = 3\n"),
        ("in part of a key", "nasa_stand = 3\n"),
        ("in a key in quotes", "\"Blue Origin\" = 3\n"),
        ("in the name of a table", "[stand.nasa]\nwidth = 3\n"),
        ("in a key on one line", "stand = { nasa = 3 }\n"),
        ("in the possessive", "title = \"NASA's stand\"\n"),
        ("before a hyphen", "title = \"A NASA-built stand\"\n"),
        ("with a hyphen between its words", "title = \"The Blue-Origin stand\"\n"),
        ("with two blanks between its words", "title = \"The Blue  Origin stand\"\n"),
        ("with a new line between its words", "body = \"\"\"\nThe stand of Space\nShuttle crews\n\"\"\"\n"),
        ("in a key of two words", "blue_origin = 3\n"),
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
    for (name, usage) in [("words.txt", "text"), ("words.json", "text"), ("words.md", "text"), ("sign.toml", "content")] {
        let text = if name.ends_with(".toml") { "title = \"The NASA stand\"\n" } else { "\"The NASA stand\"\n" };
        cases.fault(&format!("a real name in {name}"), &[&format!("packs/base/extra/{name}")], move |f| shown(f, name, usage, text));
    }
    for name in ["nasa.txt", "nasa_stand.txt", "SpaceX-gate.txt", "blue-origin.txt", "stand.soyuz.txt"] {
        cases.fault(&format!("a file named {name}"), &[&format!("packs/base/extra/{name}")], move |f| shown(f, name, "geometry", "one small thing\n"));
    }
    // With its fingerprint, because the documents don't say whether such a picture counts as text.
    cases.fault("a real name in a drawing", &["packs/base/extra/sign.svg"], |f| {
        f.write("packs/base/extra/sign.svg", SIGN)?;
        f.write(EXTRA, &Entry::ours("extra.sign", "sign.svg", "icon").with("sha256", SIGN_SHA256).text())
    });
    cases.fault("a real name on two lines of a text", &["packs/base/extra/words.txt"], |f| {
        shown(f, "words.txt", "text", "As flown by Lockheed\nMartin in May.\n")
    });
    cases.fault("a real name in marketing", &["marketing/poster.txt"], |f| f.add("marketing/poster.txt", "As flown by NASA.\n"));
    cases.fault("a real name in a text beside the code", &["crates/pump/assets/gauge.txt"], |f| f.add("crates/pump/assets/gauge.txt", "After NASA\n"));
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
        ("a table under reference", "drag = 0.3\n[reference]\nagency = \"NASA\"\npage = 3\n"),
        ("a key under source", "drag = 0.3\nsource = { nasa = 3 }\n"),
        ("a list under evidence", "drag = 0.3\nevidence = [\"The bench\", \"NASA, page 3\"]\n"),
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
    cases.honest("a notice that names a company, as its license wants", |f| {
        plant(f, &Entry::thing().with("notice", "© DLR and © Airbus Defence and Space, provided by the European Union and ESA"))
    });
    cases.honest("a file with a real name, a citation", |f| shown(f, "nasa-history.txt", "citation", "Flown on 5 May 1961.\n"));
    cases.honest("a real name in the text of code", |f| f.add("crates/pump/src/lib.rs", "pub const TABLE: &str = \"NASA, page 3\";\n"));
    cases.honest("a real name in a comment in code", |f| f.add("crates/pump/src/lib.rs", "// After NASA's tables.\n"));
    for (what, text) in [
        ("words that hold the letters of a name", "title = \"Mesa ridge, in the lee of a mesa. Vanasana.\"\n"),
        ("a word of another language", "title = \"Esa puerta, esa noche\"\n"),
        ("the words of a name far apart", "title = \"Blue light of unknown origin, and a shuttle through space\"\n"),
        ("the planet Mercury", "title = \"Mercury\"\n"),
        ("the crater Apollo", "title = \"Apollo\"\nplace = \"A crater on the far side of the Moon\"\n"),
        ("places, people that units and lines are named after, and dates", "title = \"The Kármán line over Cape Canaveral, 20 July 1969\"\n"),
    ] {
        cases.honest(what, move |f| shown(f, "places.toml", "text", text));
    }
}
