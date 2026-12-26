//! The words a ledger entry may use, and the licenses we have read.

pub const CLASSES: [&str; 4] = ["public-domain", "attribution", "purchased", "ours"];
pub const ORIGINS: [&str; 5] = ["measured-data", "procedural-code", "human-made", "ai-written", "generated"];
pub const USES: [&str; 17] = [
    "terrain",
    "sky",
    "ephemeris",
    "table",
    "content",
    "texture",
    "geometry",
    "clutter",
    "typeface",
    "icon",
    "text",
    "citation",
    "sound-effect",
    "music",
    "voice",
    "marketing",
    "tool",
];
/// What a generation model may have made (docs/tech/06, section 6).
pub const GENERATED_USES: [&str; 4] = ["clutter", "sound-effect", "voice", "marketing"];

/// What we publish our own work under: code, and everything else.
const OURS: [&str; 2] = ["GPL-3.0-or-later", "CC-BY-SA-4.0"];
/// Licenses whose terms the technical director has read, and the class each belongs to (docs/tech/06, section 5).
const READ: [(&str, &str); 12] = [
    ("CC0-1.0", "public-domain"),
    ("US-Government-Work", "public-domain"),
    ("GEBCO", "public-domain"),
    ("CC-BY-4.0", "attribution"),
    ("Copernicus-DEM", "attribution"),
    ("CTX-Mosaic", "attribution"),
    ("NAIF-Kernels", "attribution"),
    ("OFL-1.1", "attribution"),
    ("MIT", "attribution"),
    ("Apache-2.0", "attribution"),
    ("BSD-2-Clause", "attribution"),
    ("BSD-3-Clause", "attribution"),
];
/// A bought license is named after its seller, and its contract is the evidence.
const BOUGHT: &str = "LicenseRef-Purchased-";

/// Why something under this license can't ship as an asset of this class, if it can't.
pub fn refused(license: &str, class: &str) -> Option<String> {
    if class == "ours" {
        return (!OURS.contains(&license)).then(|| format!("license {license} is not one of ours: {}", OURS.join(", ")));
    }
    let parts: Vec<String> = license.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect();
    let says = |word: &str| parts.iter().any(|p| p == word);
    if says("nc") || says("noncommercial") || says("non") && says("commercial") {
        return Some(format!("license {license} is non-commercial"));
    }
    if says("sa") || says("sharealike") || says("share") && says("alike") {
        return Some(format!("license {license} is share-alike"));
    }
    let right = match READ.iter().find(|(name, _)| *name == license) {
        Some((_, class)) => class,
        None if license.len() > BOUGHT.len() && license.starts_with(BOUGHT) => "purchased",
        None => return Some(format!("license {license} is unknown. The list is xtask/src/licenses/terms.rs")),
    };
    (right != class).then(|| format!("license {license} is of the class {right} and not {class}"))
}
