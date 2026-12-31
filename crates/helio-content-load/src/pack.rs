//! The folder of a pack: which files it has, and in which order they are read.

use std::fs;
use std::path::Path;

use helio_content::{Pack, Problem};
use helio_math::digest::Digest;

use crate::family::is_id;
use crate::tree::{Fields, Item, read};

/// The language of a pack that doesn't say another.
const FIRST: &str = "en";

/// What a file is, by its name. What a file needs stands before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Pack,
    /// Everything in the folder `text`.
    Text,
    Procedure,
    Material,
    Body,
    Family,
    Work,
    Block,
    Vehicle,
    Site,
    Campaign,
}

const ENDINGS: [(&str, Kind); 9] = [
    (".procedure", Kind::Procedure),
    (".material.toml", Kind::Material),
    (".body.toml", Kind::Body),
    (".family.toml", Kind::Family),
    (".work.toml", Kind::Work),
    (".block.toml", Kind::Block),
    (".vehicle.toml", Kind::Vehicle),
    (".site.toml", Kind::Site),
    (".campaign.toml", Kind::Campaign),
];

/// Those that say something about the pack and are no part of it.
const BESIDE: [&str; 2] = ["licenses/", "scenarios/"];
const LEDGER: &str = "licenses.toml";

pub struct File {
    pub kind: Kind,
    /// Its folder and its place in it, with "/" between, such as `base/pack.toml`.
    pub name: String,
    pub text: String,
}

/// A pack as its folder holds it.
pub struct Folder {
    pub pack: Pack,
    pub language: String,
    /// In the order in which they are read.
    pub files: Vec<File>,
}

fn problem(file: &str, field: &str, why: String) -> Problem {
    Problem { file: file.into(), line: 1, field: field.into(), why }
}

/// Reads every file of a pack, and its `pack.toml`.
pub fn open(path: &Path) -> Result<Folder, Vec<Problem>> {
    let of = folder(path);
    let mut names = Vec::new();
    under(path, "", &mut names).map_err(|e| vec![problem(&of, "", format!("this folder can't be read: {e}"))])?;
    names.sort();
    let (mut files, mut problems) = (Vec::new(), Vec::new());
    for name in names {
        let Some(kind) = kind(&name) else {
            if is_content(&name) {
                problems.push(problem(&format!("{of}/{name}"), "", "nothing is known of files with such a name".into()));
            }
            continue;
        };
        let at = format!("{of}/{name}");
        match fs::read_to_string(path.join(&name)) {
            Ok(text) => files.push(File { kind, name: at, text }),
            Err(e) => problems.push(problem(&at, "", format!("this file can't be read: {e}"))),
        }
    }
    files.sort_by_key(|file| file.kind);
    let head = files.iter().find(|file| file.kind == Kind::Pack).map_or_else(
        || Err(vec![problem(&format!("{of}/pack.toml"), "", "a pack has this file, and it is missing".into())]),
        |file| read(&file.name, &file.text, head),
    );
    match head {
        Ok((pack, language)) if problems.is_empty() => Ok(Folder { pack: Pack { hash: hash(&of, &files), ..pack }, language, files }),
        Ok(_) => Err(problems),
        Err(more) => Err([problems, more].concat()),
    }
}

/// The name of the folder itself.
fn folder(path: &Path) -> String {
    let whole = path.canonicalize().unwrap_or_else(|_| path.into());
    whole.file_name().map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().into_owned())
}

fn under(top: &Path, at: &str, names: &mut Vec<String>) -> std::io::Result<()> {
    for entry in fs::read_dir(top.join(at))? {
        let entry = entry?;
        let name = format!("{at}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            under(top, &format!("{name}/"), names)?;
        } else {
            names.push(name);
        }
    }
    Ok(())
}

fn kind(name: &str) -> Option<Kind> {
    if name == "pack.toml" {
        return Some(Kind::Pack);
    }
    if !is_content(name) {
        return None;
    }
    let (_, kind) = ENDINGS.iter().copied().find(|(ending, _)| name.ends_with(ending)).unwrap_or(("", Kind::Text));
    (kind != Kind::Text || name.starts_with("text/")).then_some(kind)
}

/// Whether the game reads such a file. Pictures and sounds are the affair of others.
fn is_content(name: &str) -> bool {
    let file = name.rsplit('/').next().unwrap_or(name);
    let beside = file == LEDGER || BESIDE.iter().any(|folder| name.starts_with(folder)) || is_translated(name);
    !beside && (name.ends_with(".toml") || name.ends_with(".procedure"))
}

/// The folder of the texts in another language than the first is `text-de` and the like. `texts` reads it.
fn is_translated(name: &str) -> bool {
    name.starts_with("text-")
}

/// The folder with the texts of a pack in another language, as a problem names it.
pub fn name_of(path: &Path, language: &str) -> String {
    format!("{}/text-{language}", folder(path))
}

/// The files with the texts of a pack in another language.
pub fn translated(path: &Path, language: &str) -> Result<Vec<File>, Vec<Problem>> {
    let folder = format!("text-{language}/");
    let of = name_of(path, language);
    let mut names = Vec::new();
    under(path, &folder, &mut names).map_err(|e| vec![problem(&of, "", format!("this folder can't be read: {e}"))])?;
    names.sort();
    let wanted = names.into_iter().filter(|name| name.ends_with(".toml") && !name.ends_with(LEDGER));
    let read = |name: String| {
        let at = format!("{}/{name}", self::folder(path));
        fs::read_to_string(path.join(&name)).map(|text| File { kind: Kind::Text, name: at.clone(), text }).map_err(|e| vec![problem(&at, "", e.to_string())])
    };
    wanted.map(read).collect()
}

/// Of what stands in the files, and where. The name of the pack's folder doesn't count.
fn hash(of: &str, files: &[File]) -> u64 {
    let mut d = Digest::default();
    for file in files {
        d.text(file.name.strip_prefix(of).unwrap_or(&file.name));
        d.text(&file.text);
    }
    d.finish()
}

/// `pack.toml`, and the language in which the pack is written.
fn head(file: &Fields) -> Option<(Pack, String)> {
    let id = file.must("id")?;
    // What a player writes has ids that begin with it (docs/tech/05, section 11).
    if !id.text().is_some_and(is_id) || id.text() == Some("own") {
        id.wrong("the id of a pack has lower-case letters, digits and \"-\", begins with a letter and isn't `own`");
    }
    let needs = file.table("needs").iter().flat_map(Fields::all).filter_map(|item| Some((item.key.clone(), version(item)?))).collect();
    let pack = Pack { id: id.text()?.into(), version: version(file.must("version")?)?, needs, license: file.text("license")?.into(), hash: 0 };
    let language = file.maybe_text("language").unwrap_or_else(|| FIRST.into());
    Some((pack, language))
}

fn version(item: &Item) -> Option<String> {
    let text = item.text()?;
    if parts(text).is_none() {
        item.wrong("a version is three whole numbers, such as \"1.2.0\"");
        return None;
    }
    Some(text.into())
}

fn parts(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.split('.').map(|part| part.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// Puts each pack behind those that it needs.
pub fn in_order(mut waiting: Vec<Folder>) -> Result<Vec<Folder>, Vec<Problem>> {
    let mut problems = Vec::new();
    for (place, folder) in waiting.iter().enumerate() {
        let file = folder.files.iter().find(|file| file.kind == Kind::Pack).map_or("", |file| &file.name);
        if waiting[..place].iter().any(|other| other.pack.id == folder.pack.id) {
            problems.push(problem(file, "id", format!("there is another pack with the id `{}`", folder.pack.id)));
        }
        for (id, least) in &folder.pack.needs {
            let there = waiting.iter().find(|other| other.pack.id == *id).map(|other| &other.pack.version);
            if !there.is_some_and(|there| parts(there) >= parts(least)) {
                let is = there.map_or("isn't there".into(), |there| format!("is there as {there}"));
                problems.push(problem(file, &format!("needs.{id}"), format!("this pack needs `{id}` {least}, and that {is}")));
            }
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut ordered: Vec<Folder> = Vec::new();
    while !waiting.is_empty() {
        let ready = waiting.iter().position(|folder| folder.pack.needs.iter().all(|(id, _)| ordered.iter().any(|other| other.pack.id == *id)));
        let Some(ready) = ready else {
            let of = |folder: &Folder| problem(&format!("{}/pack.toml", folder.pack.id), "needs", "these packs need each other".into());
            return Err(waiting.iter().map(of).collect());
        };
        ordered.push(waiting.remove(ready));
    }
    Ok(ordered)
}
