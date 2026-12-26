//! The comments of a file. A mark inside quotes is no comment.

use crate::files;

pub struct Comment {
    /// Counted from 1.
    pub line: usize,
    /// Whether nothing else stands on its line.
    pub alone: bool,
    pub text: String,
}

/// Each line of comment by itself.
pub fn lines(path: &str, text: &str) -> Vec<Comment> {
    let braces = matches!(files::extension(path), "rs" | "wgsl");
    let mut found = Vec::new();
    let (mut rest, mut line, mut alone) = (text, 1, true);
    while let Some(c) = rest.chars().next() {
        let length = if braces && rest.starts_with("//") || !braces && c == '#' {
            rest.find('\n').unwrap_or(rest.len())
        } else if braces && rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |end| end + 2)
        } else {
            let length = quoted(rest, braces).unwrap_or(c.len_utf8());
            let passed = rest[..length].matches('\n').count();
            line += passed;
            alone = if passed > 0 { c == '\n' } else { alone && c.is_whitespace() };
            rest = &rest[length..];
            continue;
        };
        for (i, part) in rest[..length].split('\n').enumerate() {
            line += usize::from(i > 0);
            let text = part.trim().trim_end_matches("*/").trim_start_matches(['/', '!', '#', '*']).trim().to_owned();
            found.push(Comment { line, alone: alone || i > 0, text });
        }
        rest = &rest[length..];
        alone = false;
    }
    found
}

/// Each block of comments with the line it starts on. Lines that follow each other are joined, so that a sentence can wrap.
pub fn blocks(path: &str, text: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut last = 0;
    for comment in lines(path, text) {
        match found.last_mut() {
            Some((_, block)) if comment.alone && comment.line == last + 1 => {
                block.push(' ');
                block.push_str(&comment.text);
            }
            _ => found.push((comment.line, comment.text)),
        }
        last = comment.line;
    }
    found
}

/// The length of the quoted text that `rest` starts with, if it does.
fn quoted(rest: &str, braces: bool) -> Option<usize> {
    if braces {
        if let Some(after) = rest.strip_prefix('r') {
            let marks = after.len() - after.trim_start_matches('#').len();
            let end = format!("\"{}", &after[..marks]);
            let inside = after[marks..].strip_prefix('"')?;
            return Some(inside.find(&end).map_or(rest.len(), |i| 2 + marks + i + end.len()));
        }
        if let Some(mark) = ["'\"'", "'\\\"'"].into_iter().find(|m| rest.starts_with(m)) {
            return Some(mark.len());
        }
        return rest.starts_with('"').then(|| until(rest, "\"", true));
    }
    let mark = ["\"\"\"", "'''", "\"", "'"].into_iter().find(|m| rest.starts_with(m))?;
    Some(until(rest, mark, mark.starts_with('"')))
}

/// The length up to and with the next `mark`. If `escapes`, a backslash takes the meaning from what follows it.
fn until(rest: &str, mark: &str, escapes: bool) -> usize {
    let mut i = mark.len();
    while let Some(c) = rest[i..].chars().next() {
        if rest[i..].starts_with(mark) {
            return i + mark.len();
        }
        i += c.len_utf8();
        if escapes && c == '\\' {
            i += rest[i..].chars().next().map_or(0, char::len_utf8);
        }
    }
    rest.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_lines_and_keeps_out_of_strings() {
        let text = "/// One\n/// two\nlet a = \"http://x\"; // three\n// four\n\n// five";
        assert_eq!(blocks("a.rs", text), [(1, "One two".into()), (3, "three four".into()), (6, "five".into())]);
        assert_eq!(blocks("a.toml", "a = \"#1\" # six\nb = '\\' # seven"), [(1, "six".into()), (2, "seven".into())]);
        assert_eq!(blocks("a.toml", "a = \"\"\"\n# no \" either\n\"\"\"\n# yes"), [(4, "yes".into())]);
    }

    #[test]
    fn reads_what_only_rust_has() {
        let text = "f(r#\"// \"no\"\"#, '\"', \"\\\"// no\"); /* One\n * two */ // three\nfn a<'a>() {} // four";
        assert_eq!(blocks("a.rs", text), [(1, "One two".into()), (2, "three".into()), (3, "four".into())]);
    }
}
