//! Reads content packs: folders of TOML files (docs/tech/06, section 7). Everything that is wrong with one comes back with its
//! file, line and field, so that its author can mend it.

use std::path::Path;

use helio_content::{Block, Content, Draft, Family, Problem, Texts};

/// Reads packs, each after those that it needs, and checks all of what they define.
///
/// # Errors
/// Everything that is wrong, by file and line.
pub fn load(packs: &[&Path]) -> Result<Content, Vec<Problem>> {
    let _ = packs;
    unimplemented!("stand/content")
}

/// Reads one family file. `file` is the name that a problem gives.
///
/// # Errors
/// Everything that is wrong with it by itself. What it says of a material or a schema is asked of `among`.
pub fn family(text: &str, file: &str, among: &Content) -> Result<Family, Vec<Problem>> {
    let _ = (text, file, among);
    unimplemented!("stand/content")
}

/// Reads the text of a block, as a campaign file or another player gives it.
///
/// # Errors
/// Everything that is wrong with it.
pub fn block(text: &str, file: &str, among: &Content) -> Result<Block, Vec<Problem>> {
    let _ = (text, file, among);
    unimplemented!("stand/content")
}

/// Reads the text of a draft.
///
/// # Errors
/// Everything that is wrong with it.
pub fn draft(text: &str, file: &str, among: &Content) -> Result<Draft, Vec<Problem>> {
    let _ = (text, file, among);
    unimplemented!("stand/content")
}

/// The text of a draft. Reading that gives the same draft.
pub fn written(draft: &Draft, among: &Content) -> String {
    let _ = (draft, among);
    unimplemented!("stand/content")
}

/// Reads the texts of a pack in another language than its first.
///
/// # Errors
/// Everything that is wrong with them, a sentence that is missing included.
pub fn texts(pack: &Path, language: &str) -> Result<Texts, Vec<Problem>> {
    let _ = (pack, language);
    unimplemented!("stand/content")
}
