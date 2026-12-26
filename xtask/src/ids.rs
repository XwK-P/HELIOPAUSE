//! Finding check ids such as `TST-02`, `ORB-V9a` or `ESC-T1` in text.

/// A check id at the start of `text`: three capitals, a hyphen, perhaps V or T, digits, and at most two small letters.
pub fn leading(text: &str) -> Option<&str> {
    numbered(text, |kind| kind.is_empty() || kind == "V" || kind == "T")
}

/// A model id, such as `STR-M2`, at the start of `text`.
pub fn leading_model(text: &str) -> Option<&str> {
    numbered(text, |kind| kind == "M")
}

fn numbered(text: &str, kind: impl Fn(&str) -> bool) -> Option<&str> {
    let b = text.as_bytes();
    let run = |from: usize, is: fn(&u8) -> bool| b[from.min(b.len())..].iter().take_while(|c| is(c)).count();
    if run(0, u8::is_ascii_uppercase) != 3 || b.get(3) != Some(&b'-') {
        return None;
    }
    let digits = 4 + run(4, u8::is_ascii_uppercase);
    let letters = digits + run(digits, u8::is_ascii_digit);
    let end = letters + run(letters, u8::is_ascii_lowercase);
    let ends = text[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
    (kind(&text[4..digits]) && letters > digits && end - letters <= 2 && ends).then(|| &text[..end])
}

/// Every check id in a text.
pub fn all(text: &str) -> Vec<&str> {
    let starts = text.char_indices().filter(|(i, c)| {
        let before = text[..*i].chars().next_back();
        c.is_ascii_uppercase() && before.is_none_or(|b| !b.is_alphanumeric() && b != '-')
    });
    starts.filter_map(|(i, _)| leading(&text[i..])).collect()
}

/// The part ids of one subject share: `ORB-V` of `ORB-V9a`.
pub fn area(id: &str) -> &str {
    id.trim_end_matches(|c: char| c.is_ascii_lowercase()).trim_end_matches(|c: char| c.is_ascii_digit())
}

/// Whether `name` means `id`: the id itself, or `ORB-V9` for its part `ORB-V9a`.
pub fn means(name: &str, id: &str) -> bool {
    let whole = name.ends_with(|c: char| c.is_ascii_digit());
    id.strip_prefix(name).is_some_and(|rest| rest.is_empty() || whole && rest.bytes().all(|b| b.is_ascii_lowercase()))
}

/// The ids in the first cell of a table row: `ORB-V2a, b`, `PRP-V3, V4`. None if it holds none. An error if it starts
/// with one and goes on with something else, because an id must not be lost in silence.
pub fn listed(cell: &str) -> Option<Result<Vec<String>, String>> {
    let cell = cell.replace(['*', '`'], "");
    let mut parts = cell.split([',', '/']).flat_map(|p| p.split(" and ")).map(str::trim).filter(|p| !p.is_empty());
    let first = parts.next()?;
    let mut found = vec![leading(first)?.to_owned()];
    if found[0] != first {
        return Some(Err(cell.clone()));
    }
    for part in parts {
        let last = found.last().expect("the first is there").clone();
        let small = part.len() <= 2 && part.bytes().all(|b| b.is_ascii_lowercase());
        let next = if small {
            format!("{}{part}", last.trim_end_matches(|c: char| c.is_ascii_lowercase()))
        } else if leading(part) == Some(part) {
            part.to_owned()
        } else {
            format!("{}-{part}", &last[..3])
        };
        if leading(&next) != Some(&next) {
            return Some(Err(cell.clone()));
        }
        found.push(next);
    }
    Some(Ok(found))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_ids_and_nothing_that_only_looks_like_one() {
        assert_eq!(all("TST-02 (ORB-V9a), `ESC-T1`; REN-10's"), ["TST-02", "ORB-V9a", "ESC-T1", "REN-10"]);
        assert!(all("ORB-M9 THP-Q7 GLO-30m XTST-02 A-TST-02 TST-2x3 X-05 TST- UTF-8").is_empty());
        assert_eq!(leading_model("STR-M2)"), Some("STR-M2"));
        assert_eq!(leading_model("STR-V2"), None);
    }

    #[test]
    fn reads_the_short_forms_of_a_first_cell() {
        let ids = |cell| listed(cell).unwrap().unwrap();
        assert_eq!(ids("ORB-V2a, b"), ["ORB-V2a", "ORB-V2b"]);
        assert_eq!(ids("**PRP-V3, V4**"), ["PRP-V3", "PRP-V4"]);
        assert_eq!(ids("ORB-V16an, bn"), ["ORB-V16an", "ORB-V16bn"]);
        assert_eq!(ids("GNC-V1 and GNC-V2"), ["GNC-V1", "GNC-V2"]);
        assert!(listed("Finch 1").is_none());
        assert!(listed("ORB-V3 to V5").unwrap().is_err());
    }

    #[test]
    fn a_whole_id_means_its_parts() {
        assert!(means("ORB-V9", "ORB-V9a") && means("ORB-V9a", "ORB-V9a"));
        assert!(!means("ORB-V9a", "ORB-V9ab") && !means("ORB-V9", "ORB-V91") && !means("ORB-V9a", "ORB-V9"));
    }
}
