//! Reads the license a library names, such as `(MIT OR Apache-2.0) AND Unicode-3.0`, and says whether it goes with ours.

/// Licenses that ask for no more than a notice, so that they go with the GPL 3.0 or later, and with the exception we give
/// for Steam's library. A library under the GPL itself doesn't carry that exception, so the GPL is not here.
/// A new one goes in after the technical director has read it.
const ALLOWED: [&str; 14] = [
    "0BSD",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "BSL-1.0",
    "CC0-1.0",
    "ISC",
    "MIT",
    "MIT-0",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "Unlicense",
    "Zlib",
];

/// Of alternatives one has to be allowed, and of licenses that hold together every one.
pub fn allowed(expression: &str) -> Result<(), String> {
    // Old manifests write MIT/Apache-2.0 for a choice.
    let spaced = expression.replace('/', " OR ").replace('(', " ( ").replace(')', " ) ");
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let mut reader = Reader { words: &words, at: 0 };
    let result = reader.either()?;
    if reader.at < words.len() {
        return Err("can't be read".into());
    }
    result
}

type Answer = Result<(), String>;

struct Reader<'a> {
    words: &'a [&'a str],
    at: usize,
}

impl<'a> Reader<'a> {
    fn next_is(&mut self, word: &str) -> bool {
        let is = self.words.get(self.at).is_some_and(|w| w.eq_ignore_ascii_case(word));
        self.at += usize::from(is);
        is
    }

    /// The outer result says whether it could be read, the inner one whether it is allowed.
    fn either(&mut self) -> Result<Answer, String> {
        let mut answer = self.both()?;
        while self.next_is("OR") {
            let other = self.both()?;
            answer = answer.or(other);
        }
        Ok(answer)
    }

    fn both(&mut self) -> Result<Answer, String> {
        let mut answer = self.one()?;
        while self.next_is("AND") {
            let other = self.one()?;
            answer = answer.and(other);
        }
        Ok(answer)
    }

    fn one(&mut self) -> Result<Answer, String> {
        if self.next_is("(") {
            let inside = self.either()?;
            return if self.next_is(")") { Ok(inside) } else { Err("can't be read".into()) };
        }
        let word: &'a str = self.words.get(self.at).filter(|w| !["AND", "OR", "WITH", ")"].contains(w)).ok_or("can't be read")?;
        self.at += 1;
        let mut name = word.to_owned();
        if self.next_is("WITH") {
            name = format!("{name} WITH {}", self.words.get(self.at).ok_or("can't be read")?);
            self.at += 1;
        }
        Ok(if ALLOWED.contains(&name.as_str()) { Ok(()) } else { Err(format!("{name} is not on our list (xtask/src/spdx.rs)")) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_needs_one_good_license_and_a_sum_needs_all() {
        for good in ["MIT", "MIT/Apache-2.0", "GPL-3.0 OR MIT", "(MIT OR GPL-3.0) AND Zlib", "Apache-2.0 WITH LLVM-exception", "MIT AND ISC OR GPL-3.0"] {
            assert_eq!(allowed(good), Ok(()), "{good}");
        }
        for bad in ["GPL-3.0", "MIT AND GPL-3.0", "MIT OR", "", "(MIT", "MIT)", "MIT Zlib", "GPL-3.0 WITH LLVM-exception", "MIT WITH", "OR MIT", "mit-like"] {
            assert!(allowed(bad).is_err(), "{bad}");
        }
    }
}
