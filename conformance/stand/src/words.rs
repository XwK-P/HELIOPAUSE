//! Looks for words in the sentences that a player reads.

use crate::doc::Page;

const CHECKS: &str = "docs/design/record/07-checks-and-open-points.md";

/// The words that a document lists behind this phrase, from there to the end of the sentence. In quotation marks if `quoted`, or else with
/// commas between them.
pub fn listed(page: &Page, behind: &str, quoted: bool) -> Vec<String> {
    let text = page.text();
    let rest = text.split_once(behind).unwrap_or_else(|| panic!("the document no longer says \"{behind}\"")).1;
    let ends = [". ", ".\n", " |"].iter().flat_map(|end| rest.find(end)).min().unwrap_or(rest.len());
    let list = rest[..ends].trim_end_matches('.');
    let words: Vec<String> =
        if quoted { list.split('"').skip(1).step_by(2).map(String::from).collect() } else { list.split(',').map(|word| word.trim().to_owned()).collect() };
    if words.len() == 1 || words.iter().any(String::is_empty) {
        panic!("behind \"{behind}\" there is no list of words: \"{list}\"");
    }
    words
}

/// The first list of REC-14, which no text may have.
pub fn chance() -> Vec<String> {
    listed(&Page::read(CHECKS), "In no text a word of a first list that the test keeps: ", false)
}

/// The second, for the texts of Calls and of what people did.
pub fn judgment() -> Vec<String> {
    listed(&Page::read(CHECKS), "In the texts of Calls and of what people did, none of a second: ", false)
}

/// The words of a sentence in small letters, each with one space around it. A name in braces counts as none.
fn plain(sentence: &str) -> String {
    let mut words = String::from(" ");
    let mut inside = false;
    for c in sentence.chars() {
        inside = (inside || c == '{') && c != '}';
        if !inside && (c.is_alphanumeric() || c == '\'') {
            words.extend(c.to_lowercase());
        } else if !words.ends_with(' ') {
            words.push(' ');
        }
    }
    words + " "
}

/// Whether a sentence has this word, in any of the forms that English gives it: `scores`, `ranked`, `probabilities`. Several words
/// count as they stand, and with an "s" behind the last.
pub fn has(sentence: &str, word: &str) -> bool {
    let (sentence, word) = (plain(sentence), word.to_lowercase());
    if word.contains(' ') {
        return sentence.contains(&format!(" {word} ")) || sentence.contains(&format!(" {word}s "));
    }
    let stem = word.strip_suffix('e').or_else(|| word.strip_suffix('y')).unwrap_or(&word);
    let whole = ["", "s", "es", "d", "n", "ed", "ing", "ly", "less", "able"].iter().map(|end| format!(" {word}{end} "));
    let cut = ["ed", "ing", "ies", "ied", "ily", "able"].iter().map(|end| format!(" {stem}{end} "));
    whole.chain(cut).any(|form| sentence.contains(&form))
}

/// Which of these words a sentence has.
pub fn found<'a>(sentence: &str, words: &'a [String]) -> Vec<&'a str> {
    words.iter().map(String::as_str).filter(|word| has(sentence, word)).collect()
}
