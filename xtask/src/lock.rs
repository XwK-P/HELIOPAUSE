//! What Cargo.lock says about each package.

use serde::Deserialize;

use crate::table::CHECKER;

/// Where every library comes from.
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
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

/// Fails on whatever Cargo doesn't write today. It still reads older forms, such as a package under `[root]`, and one that we
/// passed over would be built unseen.
pub fn read(text: &str) -> Result<Vec<Package>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Lock {
        #[serde(default)]
        package: Vec<Package>,
        #[serde(rename = "version")]
        _version: Option<u8>,
        /// Patches that nothing uses.
        #[serde(rename = "patch")]
        _patch: Option<toml::Table>,
    }
    toml::from_str::<Lock>(text).map(|l| l.package).map_err(|e| format!("Cargo.lock: {e}Delete the file and run cargo check, if Cargo didn't write it so"))
}

/// Libraries that come from elsewhere than crates.io, and code of this repository that the program that judges is built with
/// and that anybody may change.
pub fn strangers(text: &str) -> Result<Vec<String>, String> {
    let all = read(text)?;
    let elsewhere = all.iter().filter_map(|p| Some((p, p.source.as_ref().filter(|source| *source != CRATES_IO)?)));
    let mut found: Vec<String> =
        elsewhere.map(|(p, source)| format!("{} {} comes from {source}. Take it from crates.io, with an exact version", p.name, p.version)).collect();
    let (_, own) = CHECKER;
    found.extend(all.iter().filter(|p| p.name == own && p.source.is_some()).map(|_| format!("{own} is ours, and the one of that name that is fetched isn't")));
    let program = CHECKER.0;
    let ours = judging(&all).into_iter().filter(|p| p.source.is_none() && ![program, own].contains(&p.name.as_str()));
    found.extend(ours.map(|p| format!("{program} would be built with {}, which anybody may change. Of our own code it may use {own} only", p.name)));
    Ok(found)
}

/// What the program that judges is built from, with itself.
fn judging(all: &[Package]) -> Vec<&Package> {
    let mut inside: Vec<&Package> = all.iter().filter(|p| p.name == CHECKER.0).collect();
    let mut seen = 0;
    while let Some(package) = inside.get(seen).copied() {
        let used = uses(package, all);
        let more: Vec<&Package> = all.iter().filter(|p| used.contains(&(&p.name, &p.version)) && !inside.contains(p)).collect();
        inside.extend(more);
        seen += 1;
    }
    inside
}

/// The libraries that the program that judges would be built from and wasn't, or not in this version or with these bytes.
pub fn new_judging(before: &str, now: &str) -> Result<Vec<String>, String> {
    let (before, now) = (read(before)?, read(now)?);
    let had = judging(&before);
    let is_new = |p: &&Package| {
        p.source.is_some() && !had.iter().any(|b| (&b.name, &b.version, &b.source, &b.checksum) == (&p.name, &p.version, &p.source, &p.checksum))
    };
    Ok(judging(&now).into_iter().filter(is_new).map(|p| format!("{} {}", p.name, p.version)).collect())
}

/// What came to `now` with another version, source or checksum than in `before`, and packages that use another version of
/// something than before: the name of the library, and words for it. One that nobody uses any more is gone, and that changes
/// nothing for the crates that stay.
pub fn changed(before: &str, now: &str) -> Result<Vec<(String, String)>, String> {
    let (before, now) = (read(before)?, read(now)?);
    let same = |a: &Package, b: &Package| (&a.name, &a.version, &a.source, &a.checksum) == (&b.name, &b.version, &b.source, &b.checksum);
    let new = |p: &&Package| !before.iter().any(|b| same(b, p));
    let kept = |p: &Package| p.source.is_none() || now.iter().any(|n| same(n, p)) || !now.iter().filter(new).any(|n| n.name == p.name);
    let mut found: Vec<(String, String)> = before.iter().filter(|p| !kept(p)).map(|p| (p.name.clone(), format!("{} {}", p.name, p.version))).collect();
    for (old, new) in before.iter().flat_map(|b| now.iter().filter(|n| (&n.name, &n.source) == (&b.name, &b.source)).map(move |n| (b, n))) {
        let (was, is) = (uses(old, &before), uses(new, &now));
        // One more version beside those it used is new code of its own and changes nothing it had.
        let left = |name: &str| was.iter().any(|used| used.0 == name && !is.contains(used));
        let other = is.iter().find(|used| left(used.0) && !was.contains(used));
        found.extend(
            other.filter(|_| old.version == new.version).map(|(name, version)| ((*name).to_owned(), format!("the {name} of {} to {version}", new.name))),
        );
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
    fn libraries_come_from_one_place_and_our_code_stays_out_of_what_judges() {
        let package = |name: &str, source: &str, uses: &str| {
            let source = if source.is_empty() { String::new() } else { format!("source='{source}'\n") };
            format!("[[package]]\nname='{name}'\nversion='1.0.0'\n{source}dependencies=[{uses}]\n")
        };
        let honest = package("xtask", "", "'fig', 'conformance-register'") + &package("ship", "", "'plum', 'conformance-register'") + &package("plum", "", "");
        for (more, count) in [
            (package("fig", CRATES_IO, "") + &package("conformance-register", "", "'fig'"), 0),
            (package("fig", "git+https://example.org/fig#1", "") + &package("conformance-register", "", "'fig'"), 1),
            (package("fig", CRATES_IO, "") + &package("conformance-register", CRATES_IO, ""), 1),
            (package("fig", CRATES_IO, "") + &package("conformance-register", "", "'plum'"), 1),
            (package("fig", "", "'plum'") + &package("conformance-register", "", ""), 2),
        ] {
            assert_eq!(strangers(&(honest.clone() + &more)).unwrap().len(), count, "{more}");
        }
        let old = format!("version = 4\n[root]\nname='fig'\nversion='1.0.0'\nsource='git+https://example.org/fig#1'\n{honest}");
        assert!(strangers(&old).unwrap_err().contains("unknown field `root`"));
        assert!(strangers(&format!("version = 4\n{honest}[[patch.unused]]\nname='fig'\nversion='1.0.0'\n")).unwrap().is_empty());
    }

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
