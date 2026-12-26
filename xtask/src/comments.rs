//! The comments of a file, with lines that follow each other joined, so that a sentence can wrap.

use crate::files;

/// Each block of comments with the line it starts on.
pub fn blocks(path: &str, text: &str) -> Vec<(usize, String)> {
    let mark = if matches!(files::extension(path), "rs" | "wgsl") { "//" } else { "#" };
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut joined = false;
    for (i, line) in text.lines().enumerate() {
        let Some((code, comment)) = split(line, mark) else {
            joined = false;
            continue;
        };
        let comment = comment.trim_start_matches(['/', '!', '#']).trim();
        let alone = code.trim().is_empty();
        match found.last_mut() {
            Some((_, block)) if joined && alone => {
                block.push(' ');
                block.push_str(comment);
            }
            _ => found.push((i + 1, comment.to_owned())),
        }
        joined = true;
    }
    found
}

/// Code and comment of a line. A mark inside quotes doesn't count.
fn split<'a>(line: &'a str, mark: &str) -> Option<(&'a str, &'a str)> {
    line.match_indices(mark).map(|(i, _)| line.split_at(i)).find(|(code, _)| code.replace("\\\"", "").matches('"').count() % 2 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_lines_and_keeps_out_of_strings() {
        let text = "/// One\n/// two\nlet a = \"http://x\"; // three\n// four\n\n// five";
        assert_eq!(blocks("a.rs", text), [(1, "One two".into()), (3, "three four".into()), (6, "five".into())]);
        assert_eq!(blocks("a.toml", "a = \"#1\" # six"), [(1, "six".into())]);
    }
}
