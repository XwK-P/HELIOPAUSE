//! An entry of the license ledger, and the honest repository of these tests.

use conformance_rules::{Folder, Planted};

pub const LEDGER: &str = "packs/base/licenses.toml";
/// Beside the files that each case adds.
pub const EXTRA: &str = "packs/base/extra/licenses.toml";
pub const THING: &str = "packs/base/extra/thing.txt";
pub const THING_TEXT: &str = "one small thing\n";
pub const THING_SHA256: &str = "451829078a5c9c5fbf96c022d3af75cfbb47a79940e8f48b7a02cfc41906d554";

/// No text by any measure, neither its name nor what it holds.
pub const PICTURE: &str = "packs/base/extra/face.png";
pub const PICTURE_BYTES: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\xff\xfe";
pub const PICTURE_SHA256: &str = "044dbe64b84ec81c26e4b498bed689fadef7c13d77b7394fd658e17783cd184a";

#[derive(Clone)]
pub struct Entry(Vec<(&'static str, String)>);

impl Entry {
    /// Something we made ourselves.
    pub fn ours(id: &str, files: &str, usage: &str) -> Entry {
        Entry(Vec::new())
            .with("id", id)
            .with("files", &[files])
            .with("source", "Made for the lab")
            .with("license", "CC-BY-SA-4.0")
            .with("class", "ours")
            .with("origin", "human-made")
            .with("use", usage)
            .with("evidence", "Drawn at the bench")
            .with("notice", "none")
    }

    /// `thing.txt`, made by somebody else, on terms the documents name as cleared.
    pub fn thing() -> Entry {
        Entry::ours("extra.thing", "thing.txt", "terrain")
            .with("source", "https://example.org/things")
            .with("license", "Copernicus-DEM")
            .with("class", "attribution")
            .with("origin", "measured-data")
            .with("evidence", "https://example.org/terms")
            .with("notice", "Contains things by Example.")
            .with("sha256", THING_SHA256)
    }

    /// `thing.txt`, bought.
    pub fn bought() -> Entry {
        Entry::thing()
            .with("license", "LicenseRef-Purchased-Example")
            .with("class", "purchased")
            .with("evidence", "The contract and the receipt are in the lab's safe")
    }

    /// `thing.txt`, which belongs to nobody.
    pub fn free() -> Entry {
        Entry::thing().with("license", "CC0-1.0").with("class", "public-domain")
    }

    /// `thing.txt`, made by the tool that the honest repository has an entry for.
    pub fn generated(usage: &str) -> Entry {
        Entry::ours("extra.thing", "thing.txt", usage).with("origin", "generated").with("made_with", "tool.noise")
    }

    #[must_use]
    pub fn with(self, key: &'static str, value: impl Into<Text>) -> Entry {
        let mut lines = self.without(key).0;
        lines.push((key, value.into().0));
        Entry(lines)
    }

    #[must_use]
    pub fn without(mut self, key: &str) -> Entry {
        self.0.retain(|(k, _)| *k != key);
        self
    }

    pub fn text(&self) -> String {
        let lines: String = self.0.iter().map(|(key, value)| format!("{key} = {value}\n")).collect();
        format!("[[asset]]\n{lines}\n")
    }
}

/// A value as TOML writes it.
pub struct Text(String);

impl From<&str> for Text {
    fn from(text: &str) -> Text {
        Text(format!("{text:?}"))
    }
}

impl<const N: usize> From<&[&str; N]> for Text {
    fn from(list: &[&str; N]) -> Text {
        Text(format!("{list:?}"))
    }
}

impl From<u32> for Text {
    fn from(number: u32) -> Text {
        Text(number.to_string())
    }
}

pub fn repository() -> Result<Folder, String> {
    let folder = Folder::new();
    for (path, text) in [
        ("packs/base/README.md", "# The base pack\n"),
        ("packs/base/families/valve.toml", "# Its drag is that of the real one.\nname = \"Valve\"\ndrag = 0.3\n"),
        ("packs/base/families/small/ring.toml", "name = \"Ring\"\n"),
        ("packs/base/scenarios/swing.toml", "name = \"First swing\"\n"),
        ("marketing/poster.txt", "A machine of yours.\n"),
        ("docs/README.md", "# Documents\n"),
        ("crates/pump/Cargo.toml", "[package]\nname = \"pump\"\n"),
        ("crates/pump/src/lib.rs", "//! The pump.\n"),
        ("crates/pump/assets/gauge.txt", "0 to 10 bar\n"),
    ] {
        folder.write(path, text)?;
    }
    let base = [
        Entry::ours("valve.families", "", "content").with("files", &["families/*.toml", "families/small/*.toml"]).with("origin", "ai-written"),
        Entry::ours("lab.scenarios", "scenarios/*.toml", "content").with("origin", "ai-written"),
    ];
    folder.write(LEDGER, &base.map(|e| e.text()).concat())?;
    let tool = Entry::ours("tool.noise", "", "tool").without("files");
    folder.write("packs/base/licenses/licenses.toml", &tool.text())?;
    folder.write("marketing/licenses.toml", &Entry::ours("poster", "poster.txt", "marketing").text())?;
    folder.write("crates/pump/assets/licenses.toml", &Entry::ours("gauge", "gauge.txt", "icon").text())?;
    Ok(folder)
}

/// Adds a folder with `thing.txt` and this entry for it.
pub fn plant(folder: &Folder, entry: &Entry) -> Planted {
    folder.write(THING, THING_TEXT)?;
    folder.write(EXTRA, &entry.text())
}
