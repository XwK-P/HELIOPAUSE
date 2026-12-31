//! Reads whole packs, file by file, each after what it can name.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use helio_content::schema::EPHEMERIS;
use helio_content::{Content, Problem, Texts};
use helio_math::digest::Digest;

use crate::pack::{self, File, Folder, Kind};
use crate::texts::{self, STEPS, places};
use crate::tree::{Fields, read};
use crate::{campaign, designs, family, world};

#[derive(Default)]
struct Loading {
    /// The id of the pack that is being read. Whatever it defines has this before its name.
    pack: String,
    content: Content,
    texts: Texts,
    has_campaign: bool,
    problems: Vec<Problem>,
}

pub fn load(packs: &[&Path]) -> Result<Content, Vec<Problem>> {
    let mut loading = Loading::default();
    let mut d = Digest::default();
    for Folder { pack, language, files } in pack::in_order(opened(packs)?)? {
        d.text(&pack.id);
        d.word(pack.hash);
        if loading.content.packs.is_empty() {
            loading.texts.language = language;
        }
        loading.pack.clone_from(&pack.id);
        loading.content.packs.push(pack);
        loading.folder(&files);
    }
    let Loading { mut content, texts, problems, .. } = loading;
    if !problems.is_empty() {
        return Err(problems);
    }
    content.texts = Arc::new(texts);
    content.hash = d.finish();
    Ok(content)
}

fn opened(packs: &[&Path]) -> Result<Vec<Folder>, Vec<Problem>> {
    let (mut folders, mut problems) = (Vec::new(), Vec::new());
    for path in packs {
        match pack::open(path) {
            Ok(folder) => folders.push(folder),
            Err(more) => problems.extend(more),
        }
    }
    if problems.is_empty() { Ok(folders) } else { Err(problems) }
}

/// What a kind of file defines, by its id.
type All<T> = fn(&mut Content) -> &mut BTreeMap<String, Arc<T>>;

impl Loading {
    /// The files stand in the order of their kinds.
    fn folder(&mut self, files: &[File]) {
        let (before, rest) = files.split_at(files.partition_point(|file| file.kind < Kind::Vehicle));
        let (vehicles, after) = rest.split_at(rest.partition_point(|file| file.kind == Kind::Vehicle));
        before.iter().for_each(|file| self.file(file));
        self.vehicles(vehicles.iter().collect());
        after.iter().for_each(|file| self.file(file));
    }

    fn file(&mut self, file: &File) {
        let made = match file.kind {
            Kind::Pack => Ok(()),
            Kind::Text => self.words(file),
            Kind::Procedure => self.procedure(file),
            Kind::Material => self.define(file, |fields, _| world::material(fields), |it| Some(&it.id), |content| &mut content.materials),
            Kind::Body => self.define(file, |fields, _| world::body(fields, &EPHEMERIS), |it| Some(&it.id), |content| &mut content.bodies),
            Kind::Family => {
                self.define(file, |fields, among| family::family(fields, among, family::Kind::Family), |it| Some(&it.id), |content| &mut content.families)
            }
            Kind::Work => self.define(file, |fields, among| family::family(fields, among, family::Kind::Work), |it| Some(&it.id), |content| &mut content.works),
            Kind::Block => self.define(file, designs::block, |it| it.id.as_deref(), |content| &mut content.blocks),
            Kind::Vehicle => self.define(file, designs::vehicle, |it| Some(&it.id), |content| &mut content.vehicles),
            Kind::Site => self.define(file, world::site, |it| Some(&it.id), |content| &mut content.sites),
            Kind::Campaign => self.campaign(file),
        };
        self.problems.extend(made.err().into_iter().flatten());
    }

    /// Reads a file and keeps what it defines, if nothing else has its id.
    fn define<T>(
        &mut self,
        file: &File,
        build: impl Fn(&Fields, &Content) -> Option<T>,
        id: impl Fn(&T) -> Option<&str>,
        all: All<T>,
    ) -> Result<(), Vec<Problem>> {
        let taken: BTreeSet<String> = all(&mut self.content).keys().cloned().collect();
        let made = read(&file.name, &file.text, |fields| {
            let made = build(fields, &self.content)?;
            let (item, id) = (fields.must("id")?, id(&made)?);
            if taken.contains(id) {
                item.wrong(format!("there is a `{id}` already"));
            }
            // A material is named in choices, where no dot can stand.
            if id.split_once('.').is_some_and(|(pack, _)| pack != self.pack) {
                item.wrong(format!("everything in this pack has an id that begins with `{}.`", self.pack));
            }
            Some(made)
        })?;
        let id = id(&made).unwrap_or_default().to_owned();
        all(&mut self.content).insert(id, Arc::new(made));
        Ok(())
    }

    /// One vehicle can be a part of another, whichever file comes first.
    fn vehicles(&mut self, mut waiting: Vec<&File>) {
        loop {
            let (before, others) = (waiting.len(), std::mem::take(&mut self.problems));
            waiting.retain(|file| {
                let there = self.content.vehicles.len();
                self.file(file);
                self.content.vehicles.len() == there
            });
            let wrong = std::mem::replace(&mut self.problems, others);
            if waiting.is_empty() || waiting.len() == before {
                return self.problems.extend(wrong);
            }
        }
    }

    fn words(&mut self, file: &File) -> Result<(), Vec<Problem>> {
        read(&file.name, &file.text, |fields| {
            put(file, fields, &mut self.texts);
            Some(())
        })
    }

    fn campaign(&mut self, file: &File) -> Result<(), Vec<Problem>> {
        let campaign = read(&file.name, &file.text, |fields| {
            if self.has_campaign {
                fields.wrong("a campaign can begin in one way only, and another file says how".into());
            }
            campaign::campaign(fields, &self.content)
        })?;
        self.has_campaign = true;
        self.content.campaign = Arc::new(campaign);
        Ok(())
    }

    /// The text of a Procedure goes along as it is. `helio-procedure` reads it, and here only its id is wanted.
    fn procedure(&mut self, file: &File) -> Result<(), Vec<Problem>> {
        let line = file.text.lines().position(|line| line.starts_with("procedure "));
        let wrong = |why: String| vec![Problem { file: file.name.clone(), line: line.map_or(1, |line| line as u32 + 1), field: "id".into(), why }];
        let header = line.and_then(|line| file.text.lines().nth(line)).and_then(|line| line.rsplit_once('"'));
        let id = header.and_then(|(_, rest)| rest.trim_start().strip_prefix("id ")).and_then(|rest| rest.split_whitespace().next());
        let id = id.ok_or_else(|| wrong("it begins with a line such as: procedure \"Static fire\" id base.static-fire language 1".into()))?;
        if id.split_once('.').is_none_or(|(pack, _)| pack != self.pack) {
            return Err(wrong(format!("everything in this pack has an id that begins with `{}.`", self.pack)));
        }
        if self.content.procedures.insert(id.into(), file.text.as_str().into()).is_some() {
            return Err(wrong(format!("there is a `{id}` already")));
        }
        Ok(())
    }
}

/// Adds the sentences of a file, or its steps.
fn put(file: &File, fields: &Fields, texts: &mut Texts) {
    if file.name.rsplit('/').next() == Some(STEPS) {
        texts::steps(fields, texts);
    } else {
        texts::words(fields, &mut texts.words);
    }
}

/// The texts of one pack in the language of these files.
fn spoken(language: &str, files: &[File]) -> Result<Texts, Vec<Problem>> {
    let mut texts = Texts { language: language.into(), ..Texts::default() };
    let mut problems = Vec::new();
    for file in files.iter().filter(|file| file.kind == Kind::Text) {
        let read = read(&file.name, &file.text, |fields| {
            put(file, fields, &mut texts);
            Some(())
        });
        problems.extend(read.err().into_iter().flatten());
    }
    if problems.is_empty() { Ok(texts) } else { Err(problems) }
}

/// The texts of a pack in another language. They have every sentence of its first, with nothing in braces that isn't there too.
pub fn texts(path: &Path, language: &str) -> Result<Texts, Vec<Problem>> {
    let folder = pack::open(path)?;
    let first = spoken(&folder.language, &folder.files)?;
    if language == folder.language {
        return Ok(first);
    }
    let texts = spoken(language, &pack::translated(path, language)?)?;
    let mut problems = Vec::new();
    let mut wrong = |field: &str, why: &str| problems.push(Problem { file: pack::name_of(path, language), line: 1, field: field.into(), why: why.into() });
    for (key, original) in &first.words {
        let known = places(original).unwrap_or_default();
        match texts.words.get(key) {
            None => wrong(key, "this sentence is missing"),
            Some(said) if places(said).unwrap_or_default().iter().any(|name| !known.contains(name)) => wrong(key, "nothing fills one of its names in braces"),
            Some(_) => {}
        }
    }
    texts.words.keys().filter(|key| !first.words.contains_key(*key)).for_each(|key| wrong(key, "the first language has no such sentence"));
    // A step in other words is still the same step.
    let same_steps = texts.steps.iter().map(|step| (&step.id, &step.when, &step.until)).eq(first.steps.iter().map(|step| (&step.id, &step.when, &step.until)));
    if !same_steps || texts.terms.len() != first.terms.len() {
        wrong("step", "the steps and terms are those of the first language, in the same order");
    }
    if problems.is_empty() { Ok(texts) } else { Err(problems) }
}
