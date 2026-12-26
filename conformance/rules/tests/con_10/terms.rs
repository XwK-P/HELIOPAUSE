//! What an entry says: its fields, its license, and what may be generated.

use conformance_rules::Cases;

use crate::entry::{EXTRA, Entry, THING, plant};

const TOOLS: &str = "packs/base/licenses/licenses.toml";

pub fn add(cases: &mut Cases) {
    fields(cases);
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
        fault(cases, &format!("something of ours with an empty {key}"), Entry::ours("extra.thing", "thing.bin", "content").with(key, ""));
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
    fault(cases, "no class", Entry::thing().without("class"));
    for (key, words) in [("class", ["public-domain", "purchased"]), ("origin", ["human-made", "procedural-code"]), ("use", ["sky", "citation"])] {
        for word in words {
            cases.honest(&format!("the {key} {word}"), move |f| plant(f, &Entry::thing().with(key, word)));
        }
    }
    fault(cases, "a territory", Entry::thing().with("territory", "Europe"));
    fault(cases, "a territory that is the whole world", Entry::thing().with("territory", "worldwide"));
    fault(cases, "an empty territory", Entry::thing().with("territory", ""));
    fault(cases, "a revenue cap", Entry::thing().with("revenue_cap", 100_000));
    fault(cases, "a revenue cap of 0", Entry::thing().with("revenue_cap", 0));
    fault(cases, "a revenue cap on something of ours", Entry::ours("extra.thing", "thing.bin", "content").with("revenue_cap", 100_000));
    cases.honest("conditions", |f| plant(f, &Entry::thing().with("conditions", "The notice goes to every territory we sell in.")));
}

fn licenses(cases: &mut Cases) {
    for license in ["CC-BY-NC-4.0", "CC-BY-SA-4.0", "CC-BY-NC-SA-4.0", "cc-by-nc-4.0", "CC BY-NC 4.0", "ODbL-1.0", "CC-BY-4.0 AND CC-BY-NC-4.0", "Example-1.0"]
    {
        fault(cases, &format!("the license {license}"), Entry::thing().with("license", license));
    }
    for class in ["ours", "public-domain", "purchased"] {
        let entry = Entry::thing().with("license", "CC-BY-NC-4.0").with("class", class);
        fault(cases, &format!("a non-commercial license under the class {class}"), entry);
    }
    // The documents list CC BY 4.0 and CC0 among the cleared terms.
    for license in ["CC-BY-4.0", "CC0-1.0"] {
        cases.honest(&format!("the license {license}"), move |f| plant(f, &Entry::thing().with("license", license)));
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
    for (origin, usage) in [("ai-written", "text"), ("procedural-code", "texture"), ("human-made", "music")] {
        cases.honest(&format!("{origin}, for {usage}"), move |f| plant(f, &Entry::ours("extra.thing", "thing.bin", usage).with("origin", origin)));
    }
}

/// The same rules hold for an entry that has no file, and in every folder with a ledger.
fn every_ledger(cases: &mut Cases) {
    let tool = || Entry::ours("tool.voice", "", "tool").without("files").with("origin", "procedural-code");
    cases.honest("a second tool", move |f| f.add(TOOLS, &tool().text()));
    for (name, entry) in [
        ("no evidence", tool().without("evidence")),
        ("a non-commercial license", tool().with("license", "CC-BY-NC-4.0")),
        ("a revenue cap", tool().with("revenue_cap", 100_000)),
    ] {
        cases.fault(&format!("a tool with {name}"), &[TOOLS], move |f| f.add(TOOLS, &entry.text()));
    }
    for ledger in ["marketing/licenses.toml", "crates/pump/assets/licenses.toml"] {
        cases.fault(&format!("an empty notice in {ledger}"), &[ledger], move |f| f.swap(ledger, "notice = \"none\"", "notice = \"\""));
    }
}
