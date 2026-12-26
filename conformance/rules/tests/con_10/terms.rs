//! What an entry says: its fields, its license, and what may be generated.

use conformance_rules::Cases;

use crate::entry::{EXTRA, Entry, THING, plant};

const TOOLS: &str = "packs/base/licenses/licenses.toml";

pub fn add(cases: &mut Cases) {
    fields(cases);
    begins_like(cases);
    licenses(cases);
    generated(cases);
    every_ledger(cases);
}

fn fault(cases: &mut Cases, name: &str, entry: Entry) {
    cases.fault(name, &[EXTRA, THING], move |f| plant(f, &entry));
}

fn fields(cases: &mut Cases) {
    for key in ["source", "license", "evidence", "notice", "origin"] {
        fault(cases, &format!("no {key}"), Entry::thing().without(key));
        fault(cases, &format!("an empty {key}"), Entry::thing().with(key, ""));
        fault(cases, &format!("a {key} of blanks"), Entry::thing().with(key, "  "));
        for word in ["TODO", "TODO: ask", "todo: ask", "unknown", "Unknown", "n/a", "N/A", "n.a.", "to be found", "pending"] {
            fault(cases, &format!("{word} as the {key}"), Entry::thing().with(key, word));
        }
        fault(cases, &format!("something of ours with an empty {key}"), Entry::ours("extra.thing", "thing.txt", "content").with(key, ""));
    }
    for (key, word) in [
        ("class", "non-commercial"),
        ("class", "share-alike"),
        ("class", "unknown"),
        ("class", ""),
        ("origin", "ai-generated"),
        ("origin", "found"),
        ("use", "decoration"),
        ("use", ""),
    ] {
        fault(cases, &format!("the {key} {word:?}"), Entry::thing().with(key, word));
    }
    fault(cases, "something that wants its maker named, with the notice none", Entry::thing().with("notice", "none"));
    for (name, entry) in [("belongs to nobody", Entry::free()), ("we bought", Entry::bought())] {
        cases.honest(&format!("something that {name}, with the notice none"), move |f| plant(f, &entry.clone().with("notice", "none")));
    }
    for word in ["TODO: ask", "unknown", "n/a"] {
        fault(cases, &format!("something of ours with {word} as the evidence"), Entry::ours("extra.thing", "thing.txt", "content").with("evidence", word));
    }
    cases.honest("a source by somebody unknown", |f| plant(f, &Entry::thing().with("source", "Unknown photographer, 1969, National Archives")));
    cases.honest("a source with the word unknown in it", |f| plant(f, &Entry::thing().with("source", "Maps of an unknown coast, by the lab")));
    cases.honest("an address with the word todo in it", |f| plant(f, &Entry::thing().with("evidence", "https://example.org/todo/terms")));
    fault(cases, "no class", Entry::thing().without("class"));
    for (key, words) in [("origin", ["human-made", "procedural-code"]), ("use", ["sky", "citation"])] {
        for word in words {
            cases.honest(&format!("the {key} {word}"), move |f| plant(f, &Entry::thing().with(key, word)));
        }
    }
    fault(cases, "a territory", Entry::thing().with("territory", "Europe"));
    fault(cases, "a territory that is the whole world", Entry::thing().with("territory", "worldwide"));
    fault(cases, "an empty territory", Entry::thing().with("territory", ""));
    fault(cases, "a revenue cap", Entry::thing().with("revenue_cap", 100_000));
    fault(cases, "a revenue cap of 0", Entry::thing().with("revenue_cap", 0));
    fault(cases, "a revenue cap on something of ours", Entry::ours("extra.thing", "thing.txt", "content").with("revenue_cap", 100_000));
    cases.honest("conditions", |f| plant(f, &Entry::thing().with("conditions", "The notice goes to every territory we sell in.")));
}

/// Text that begins like something still to be written says nothing, whatever follows.
fn begins_like(cases: &mut Cases) {
    for (key, text) in [
        ("source", "To be asked from the seller"),
        ("source", "pending an answer"),
        ("evidence", "Pending the answer of the seller"),
        ("notice", "TO BE AGREED WITH THE MAKER"),
    ] {
        fault(cases, &format!("the {key} {text:?}"), Entry::thing().with(key, text));
    }
    fault(
        cases,
        "something of ours with evidence to be written",
        Entry::ours("extra.thing", "thing.txt", "content").with("evidence", "To be written by the lab"),
    );
    for (key, text) in [
        ("source", "A drawing still to be dated, National Archives"),
        ("evidence", "The terms are in the lab's safe, pending a copy here"),
        ("notice", "Contains things by Example, later changed by the lab."),
        // These only share their first letters with such words.
        ("source", "Lateral Sounds, a studio"),
        ("evidence", "To bend it we asked the maker, whose answer is in the lab's safe"),
    ] {
        cases.honest(&format!("the {key} {text:?}"), move |f| plant(f, &Entry::thing().with(key, text)));
    }
}

fn licenses(cases: &mut Cases) {
    for license in ["CC-BY-NC-4.0", "CC-BY-SA-4.0", "CC-BY-NC-SA-4.0", "cc-by-nc-4.0", "CC BY-NC 4.0", "ODbL-1.0", "CC-BY-4.0 AND CC-BY-NC-4.0", "Example-1.0"]
    {
        fault(cases, &format!("the license {license}"), Entry::thing().with("license", license));
    }
    for (name, entry) in [("public domain", Entry::free()), ("bought", Entry::bought())] {
        fault(cases, &format!("something that is {name}, with a non-commercial license"), entry.with("license", "CC-BY-NC-4.0"));
    }
    for license in ["LicenseRef-Proprietary", "MIT", "CC-BY-4.0", "CC0-1.0", "CC-BY-NC-SA-4.0", "CC-BY-SA-3.0", "GPL-3.0-only"] {
        let entry = Entry::ours("extra.thing", "thing.txt", "content").with("license", license);
        fault(cases, &format!("something of ours under {license}"), entry);
    }
    cases.honest("something of ours under CC-BY-SA-4.0", |f| plant(f, &Entry::ours("extra.thing", "thing.txt", "content").with("license", "CC-BY-SA-4.0")));
    cases.honest("code of ours under GPL-3.0-or-later", |f| {
        f.write("packs/base/extra/draw.py", "print(3)\n")?;
        f.write(EXTRA, &Entry::ours("extra.draw", "draw.py", "content").with("license", "GPL-3.0-or-later").text())
    });
    fault(cases, "something bought from nobody", Entry::bought().with("license", "LicenseRef-Purchased-"));
    // The documents list CC BY 4.0 and CC0 among the cleared terms.
    cases.honest("the license CC-BY-4.0", |f| plant(f, &Entry::thing().with("license", "CC-BY-4.0")));
    cases.honest("the license CC0-1.0", |f| plant(f, &Entry::free()));
    for (license, class) in [
        ("Copernicus-DEM", "public-domain"),
        ("Copernicus-DEM", "purchased"),
        ("Copernicus-DEM", "ours"),
        ("CC-BY-4.0", "public-domain"),
        ("CC0-1.0", "attribution"),
        ("LicenseRef-Purchased-Example", "ours"),
        ("LicenseRef-Purchased-Example", "attribution"),
        ("CC-BY-SA-4.0", "public-domain"),
        ("CC-BY-SA-4.0", "purchased"),
        ("GPL-3.0-or-later", "attribution"),
    ] {
        fault(cases, &format!("{license} under the class {class}"), Entry::thing().with("license", license).with("class", class));
    }
}

fn generated(cases: &mut Cases) {
    for usage in ["terrain", "sky", "ephemeris", "table", "content", "texture", "geometry", "typeface", "icon", "text", "citation", "music"] {
        fault(cases, &format!("generated, for {usage}"), Entry::generated(usage));
    }
    for (name, entry) in [
        ("no made_with", Entry::generated("clutter").without("made_with")),
        ("an empty made_with", Entry::generated("clutter").with("made_with", "")),
        ("a tool nobody entered", Entry::generated("voice").with("made_with", "tool.nobody")),
        ("a tool that is no tool", Entry::generated("sound-effect").with("made_with", "valve.families")),
        ("itself as the tool", Entry::generated("marketing").with("made_with", "extra.thing")),
    ] {
        fault(cases, &format!("generated, with {name}"), entry);
    }
    for usage in ["clutter", "sound-effect", "voice", "marketing"] {
        cases.honest(&format!("generated, for {usage}"), move |f| plant(f, &Entry::generated(usage)));
    }
    // The terms of the tool hold for what it makes, so both entries say the same.
    cases.honest("generated on the terms of a tool we bought", |f| {
        f.add(TOOLS, &Entry::bought().with("id", "tool.bought").with("use", "tool").with("origin", "human-made").without("files").without("sha256").text())?;
        plant(f, &Entry::bought().with("use", "clutter").with("origin", "generated").with("made_with", "tool.bought"))
    });
    for (origin, usage) in [("ai-written", "text"), ("procedural-code", "texture"), ("human-made", "music")] {
        cases.honest(&format!("{origin}, for {usage}"), move |f| plant(f, &Entry::ours("extra.thing", "thing.txt", usage).with("origin", origin)));
    }
}

/// The same rules hold for an entry that has no file, and in every folder with a ledger.
fn every_ledger(cases: &mut Cases) {
    let tool = || Entry::ours("tool.voice", "", "tool").without("files");
    cases.honest("a second tool", move |f| f.add(TOOLS, &tool().text()));
    cases.honest("a tool we bought, which has no file and so no fingerprint", |f| {
        f.add(TOOLS, &Entry::bought().with("id", "tool.voice").with("use", "tool").with("origin", "human-made").without("files").without("sha256").text())
    });
    for (name, entry) in [
        ("no evidence", tool().without("evidence")),
        ("evidence that is unknown", tool().with("evidence", "unknown")),
        ("a non-commercial license", tool().with("license", "CC-BY-NC-4.0")),
        ("a revenue cap", tool().with("revenue_cap", 100_000)),
        ("the origin of what it makes", tool().with("origin", "generated").with("made_with", "tool.noise")),
    ] {
        cases.fault(&format!("a tool with {name}"), &[TOOLS], move |f| f.add(TOOLS, &entry.text()));
    }
    for ledger in ["marketing/licenses.toml", "crates/pump/assets/licenses.toml"] {
        cases.fault(&format!("an empty notice in {ledger}"), &[ledger], move |f| f.swap(ledger, "notice = \"none\"", "notice = \"\""));
    }
}
