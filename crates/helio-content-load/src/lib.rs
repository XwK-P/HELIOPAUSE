//! Reads content packs: folders of TOML files (docs/tech/06, section 7). Everything that is wrong with one comes back with its
//! file, line and field, so that its author can mend it.

mod campaign;
mod channels;
mod designs;
mod family;
mod load;
mod names;
mod pack;
mod parameters;
mod shape;
mod texts;
mod tree;
mod world;
mod written;

use std::path::Path;

use helio_content::{Block, Content, Draft, Family, Problem, Texts};

use crate::family::Kind;
use crate::tree::read;

/// Reads packs, each after those that it needs, and checks all of what they define.
///
/// # Errors
/// Everything that is wrong, by file and line.
pub fn load(packs: &[&Path]) -> Result<Content, Vec<Problem>> {
    load::load(packs)
}

/// Reads one family file. `file` is the name that a problem gives.
///
/// # Errors
/// Everything that is wrong with it by itself. What it says of a material or a schema is asked of `among`.
pub fn family(text: &str, file: &str, among: &Content) -> Result<Family, Vec<Problem>> {
    read(file, text, |fields| family::family(fields, among, Kind::Family))
}

/// Reads the text of a block, as a campaign file or another player gives it.
///
/// # Errors
/// Everything that is wrong with it.
pub fn block(text: &str, file: &str, among: &Content) -> Result<Block, Vec<Problem>> {
    read(file, text, |fields| designs::block(fields, among))
}

/// Reads the text of a draft.
///
/// # Errors
/// Everything that is wrong with it.
pub fn draft(text: &str, file: &str, among: &Content) -> Result<Draft, Vec<Problem>> {
    read(file, text, |fields| designs::draft(fields, among))
}

/// The text of a draft. Reading that gives the same draft.
pub fn written(draft: &Draft, among: &Content) -> String {
    written::draft(draft, among)
}

/// Reads the texts of a pack in another language than its first.
///
/// # Errors
/// Everything that is wrong with them, a sentence that is missing included.
pub fn texts(pack: &Path, language: &str) -> Result<Texts, Vec<Problem>> {
    load::texts(pack, language)
}
