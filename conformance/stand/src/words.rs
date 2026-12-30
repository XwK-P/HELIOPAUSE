//! Looks for words in the sentences that a player reads.

/// The first list of REC-14 (docs/design/record/07), which no text may have.
pub const CHANCE: &[&str] = &["chance", "probability", "reliability", "score", "grade", "rating", "rank", "streak", "success rate", "success rates"];
/// The second, for the texts of Calls and of what people did.
pub const JUDGMENT: &[&str] = &["correct", "wrong", "mistake", "well done", "blame", "fault of"];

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
/// count only as they stand.
pub fn has(sentence: &str, word: &str) -> bool {
    let (sentence, word) = (plain(sentence), word.to_lowercase());
    if word.contains(' ') {
        return sentence.contains(&format!(" {word} "));
    }
    let stem = word.strip_suffix('e').or_else(|| word.strip_suffix('y')).unwrap_or(&word);
    let whole = ["", "s", "es", "d", "n", "ed", "ing", "ly", "less", "able"].iter().map(|end| format!(" {word}{end} "));
    let cut = ["ed", "ing", "ies", "ied", "ily", "able"].iter().map(|end| format!(" {stem}{end} "));
    whole.chain(cut).any(|form| sentence.contains(&form))
}

/// Which of these words a sentence has.
pub fn found<'a>(sentence: &str, words: &[&'a str]) -> Vec<&'a str> {
    words.iter().copied().filter(|word| has(sentence, word)).collect()
}
