//! What Cargo.lock says about each package.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// Where it was fetched from. None for our own.
    pub source: Option<String>,
    pub checksum: Option<String>,
}

pub fn read(text: &str) -> Result<Vec<Package>, String> {
    #[derive(Deserialize)]
    struct Lock {
        #[serde(default)]
        package: Vec<Package>,
    }
    toml::from_str::<Lock>(text).map(|l| l.package).map_err(|e| format!("Cargo.lock: {e}"))
}

/// Libraries of `before` that are in `now` with another version, source or checksum. One that nobody uses any more is gone
/// from `now` altogether, and that changes nothing for the crates that stay.
pub fn changed(before: &str, now: &str) -> Result<Vec<String>, String> {
    let now = read(now)?;
    let kept = |p: &Package| p.source.is_none() || now.contains(p) || !now.iter().any(|n| n.name == p.name);
    Ok(read(before)?.into_iter().filter(|p| !kept(p)).map(|p| format!("{} {}", p.name, p.version)).collect())
}
