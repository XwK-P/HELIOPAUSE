//! What Cargo.lock says about each package.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// Where it was fetched from. None for our own.
    pub source: Option<String>,
    pub checksum: Option<String>,
    /// Each with its version if the file holds several of that name.
    #[serde(default)]
    pub dependencies: Vec<String>,
}

pub fn read(text: &str) -> Result<Vec<Package>, String> {
    #[derive(Deserialize)]
    struct Lock {
        #[serde(default)]
        package: Vec<Package>,
    }
    toml::from_str::<Lock>(text).map(|l| l.package).map_err(|e| format!("Cargo.lock: {e}"))
}

/// Libraries of `before` that came to `now` with another version, source or checksum, and packages that use another version of
/// one than before. A library that nobody uses any more is gone, and that changes nothing for the crates that stay.
pub fn changed(before: &str, now: &str) -> Result<Vec<String>, String> {
    let (before, now) = (read(before)?, read(now)?);
    let same = |a: &Package, b: &Package| (&a.name, &a.version, &a.source, &a.checksum) == (&b.name, &b.version, &b.source, &b.checksum);
    let new = |p: &&Package| !before.iter().any(|b| same(b, p));
    let kept = |p: &Package| p.source.is_none() || now.iter().any(|n| same(n, p)) || !now.iter().filter(new).any(|n| n.name == p.name);
    let mut found: Vec<String> = before.iter().filter(|p| !kept(p)).map(|p| format!("{} {}", p.name, p.version)).collect();
    for (old, new) in before.iter().flat_map(|b| now.iter().filter(|n| (&n.name, &n.source) == (&b.name, &b.source)).map(move |n| (b, n))) {
        let (was, is) = (uses(old, &before), uses(new, &now));
        // One more version beside those it used is new code of its own and changes nothing it had.
        let left = |name: &str| was.iter().any(|used| used.0 == name && !is.contains(used));
        let other = is.iter().find(|used| left(used.0) && !was.contains(used));
        found.extend(other.filter(|_| old.version == new.version).map(|(name, version)| format!("the {name} of {} to {version}", new.name)));
    }
    Ok(found)
}

/// Name and version of what a package uses.
fn uses<'a>(package: &'a Package, all: &'a [Package]) -> Vec<(&'a str, &'a str)> {
    let named = package.dependencies.iter().filter_map(|d| {
        let mut words = d.split(' ');
        let name = words.next()?;
        let version = words.next().or_else(|| all.iter().find(|p| p.name == name).map(|p| p.version.as_str()))?;
        Some((name, version))
    });
    named.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_two_versions_may_go_if_nobody_else_moves_to_the_other() {
        let package = |name: &str, version: &str, uses: &str| {
            format!("[[package]]\nname='{name}'\nversion='{version}'\nsource='registry'\nchecksum='{name}{version}'\ndependencies=[{uses}]\n")
        };
        let ours = |uses: &str| format!("[[package]]\nname='ours'\nversion='0.1.0'\ndependencies=[{uses}]\n");
        let both = package("fig", "1.0.0", "") + &package("fig", "2.0.0", "");
        let before = both.clone() + &package("jam", "1.0.0", "'fig 2.0.0'") + &ours("'fig 1.0.0'");
        for (now, count) in [
            (package("fig", "2.0.0", "") + &package("jam", "1.0.0", "'fig'") + &ours(""), 0),
            (package("fig", "2.0.0", "") + &package("jam", "1.0.0", "'fig'") + &ours("'fig'"), 1),
            (package("fig", "2.1.0", "") + &package("jam", "1.0.0", "'fig'") + &ours(""), 3),
            (both.clone() + &package("jam", "1.0.0", "'fig 1.0.0'") + &ours("'fig 1.0.0'"), 1),
            (both + &package("jam", "1.0.0", "'fig 2.0.0'") + &ours("'fig 1.0.0', 'fig 2.0.0', 'jam'"), 0),
        ] {
            assert_eq!(changed(&before, &now).unwrap().len(), count, "{now}");
        }
    }
}
