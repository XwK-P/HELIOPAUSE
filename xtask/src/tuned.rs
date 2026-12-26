//! A case can't test the number it was used to pick (docs/tech/07, section 1).

use crate::register::index;
use crate::register::rows::{self, Placed};
use crate::{comments, files, ids};

const FORMS: &str = "write \"Tuned to <case> for <model>\" or \"Tuned by judgment\"";

pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let rows = rows::read()?;
    let known: Vec<String> = index::read()?.into_keys().collect();
    let mut found = Vec::new();
    for placed in &rows {
        // Another row of the same case is the same flight or test.
        let tuned = |model: &String| rows.iter().any(|p| p.row.id == placed.row.id && p.row.tuned_for.contains(model));
        let both = placed.row.evidence_for.iter().filter(|m| tuned(m));
        found.extend(both.map(|m| format!("{}: evidence for {m}, and a number of {m} was tuned to {}", placed.name(), placed.row.id)));
    }
    for top in ["crates", "packs"] {
        for path in files::below(top).map_err(|e| format!("{top}: {e}"))? {
            if matches!(files::extension(&path), "rs" | "wgsl" | "toml" | "py") {
                let blocks = comments::blocks(&path, &files::read(&path)?);
                found.extend(
                    blocks
                        .iter()
                        .flat_map(|(line, block)| claims(block, &rows, &known).into_iter().map(move |p| (line, p)))
                        .map(|(line, p)| format!("{path}:{line}: {p}")),
                );
            }
        }
    }
    Ok(found)
}

/// What is wrong with the numbers one comment calls Tuned. In small letters the word can also mean something else, so
/// there it counts only if the comment names a case.
fn claims(comment: &str, rows: &[Placed], known: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let names_a_case = !ids::all(comment).is_empty();
    // Lower case by hand, because other letters could change their length.
    for (i, word) in comment.to_ascii_lowercase().match_indices("tuned") {
        if !comment[i..].starts_with("Tuned") && !names_a_case {
            continue;
        }
        let (before, rest) = (comment[..i].chars().next_back(), &comment[i + word.len()..]);
        if before.is_some_and(char::is_alphanumeric) || rest.starts_with(char::is_alphanumeric) || after(rest, " by judgment").is_some() {
            continue;
        }
        let Some((cases, models)) = fitted(rest) else {
            found.push(format!("a Tuned number names no case: {FORMS}"));
            continue;
        };
        for case in cases {
            if !known.iter().any(|id| ids::means(case, id)) {
                found.push(format!("tuned to {case}, which is not in the register"));
            }
            let its = rows.iter().map(|p| &p.row).filter(|r| ids::means(case, &r.id));
            let both = its.flat_map(|r| r.evidence_for.iter().filter(|m| models.contains(&m.as_str())).map(move |m| (&r.id, m)));
            found.extend(both.map(|(id, m)| format!("tuned to {id} for {m}, and the register lists {id} as evidence for {m}")));
        }
    }
    found
}

/// Reads ` to STR-V9, STR-V10 for STR-M2 and STR-M3`.
fn fitted(text: &str) -> Option<(Vec<&str>, Vec<&str>)> {
    let (cases, rest) = list(after(text, " to ")?, ids::leading)?;
    let (models, _) = list(after(rest, " for ")?, ids::leading_model)?;
    Some((cases, models))
}

/// What follows a word at the start of a text, in capitals or not.
fn after<'t>(text: &'t str, word: &str) -> Option<&'t str> {
    let start = text.get(..word.len())?;
    start.eq_ignore_ascii_case(word).then(|| &text[word.len()..])
}

fn list(text: &str, one: fn(&str) -> Option<&str>) -> Option<(Vec<&str>, &str)> {
    let mut found = vec![one(text)?];
    let mut rest = &text[found[0].len()..];
    while let Some((next, after)) = [", ", " and "].iter().find_map(|s| after(rest, s)).and_then(|t| one(t).map(|n| (n, &t[n.len()..]))) {
        found.push(next);
        rest = after;
    }
    Some((found, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tuned_number_names_its_case_and_that_case_is_no_evidence() {
        let text = "[[check]]\nid='ABC-V1a'\nquantity='q'\nat_most=1\nunit=''\nsource='s'\nvenue='component test'\nstate='target'\nevidence_for=['ABC-M1']";
        let rows = rows::parse("r.toml", text).unwrap();
        for (comment, wrong) in [
            ("Tuned to ABC-V1a for ABC-M1.", 1),
            ("Tuned to ABC-V1 for ABC-M2 and ABC-M1.", 1),
            ("Tuned to ABC-V1a for ABC-M2.", 0),
            ("Tuned to ABC-V7 for ABC-M2.", 1),
            ("Tuned by judgment.", 0),
            ("(Tuned)", 1),
            ("Tuned to two flights.", 1),
            ("Tuned by judgment, and this one Tuned to feel right", 1),
            ("Untuned and Tunedness", 0),
            ("tuned to match ABC-V1a", 1),
            ("TUNED TO ABC-V1a FOR ABC-M2. TUNED BY JUDGMENT", 0),
            ("Hand-tuned until ABC-V1a passed", 1),
            ("a finely tuned instrument", 0),
        ] {
            assert_eq!(claims(comment, &rows, &["ABC-V1a".to_owned()]).len(), wrong, "{comment}");
        }
    }
}
