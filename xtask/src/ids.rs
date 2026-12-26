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

/// Whether an id is surely one of our checks. `STS-1` and `STS-107` are flights, so without a letter it takes two digits.
pub fn ours(id: &str) -> bool {
    let number = id.trim_start_matches(|c: char| !c.is_ascii_digit()).trim_end_matches(|c: char| c.is_ascii_lowercase());
    !area(id).ends_with('-') || number.len() == 2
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

/// The ids in the first cell of a table row: `ORB-V2a, b`, `PRP-V3, V4`, `SWX-V9a–d`. None if it holds none. An error if
/// it starts with one and goes on with something else, because an id must not be lost in silence.
pub fn listed(cell: &str) -> Option<Result<Vec<String>, String>> {
    let cell = cell.replace(['*', '`'], "");
    leading(&cell)?;
    let mut found: Vec<String> = Vec::new();
    for part in cell.split([',', '/']).flat_map(|p| p.split(" and ")).map(str::trim).filter(|p| !p.is_empty()) {
        let (first, last) = part.split_once('–').map_or((part, None), |(first, last)| (first.trim(), Some(last.trim())));
        let first = in_full(first, found.last());
        if leading(&first) != Some(&first) {
            return Some(Err(cell));
        }
        let more = last.map_or(Some(Vec::new()), |last| up_to(&first, last));
        found.push(first);
        match more {
            Some(more) => found.extend(more),
            None => return Some(Err(cell)),
        }
    }
    Some(Ok(found))
}

/// `b` after `ORB-V2a` is `ORB-V2b`, and `V4` after `PRP-V3` is `PRP-V4`.
fn in_full(part: &str, before: Option<&String>) -> String {
    let Some(before) = before.filter(|_| leading(part) != Some(part)) else { return part.to_owned() };
    if part.len() <= 2 && part.bytes().all(|b| b.is_ascii_lowercase()) {
        return format!("{}{part}", before.trim_end_matches(|c: char| c.is_ascii_lowercase()));
    }
    format!("{}-{part}", &before[..3])
}

/// The parts after `first` up to the letter `last`.
fn up_to(first: &str, last: &str) -> Option<Vec<String>> {
    let whole = first.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let letter = |s: &str| s.parse::<char>().ok().filter(char::is_ascii_lowercase);
    let (from, to) = (letter(&first[whole.len()..])?, letter(last)?);
    (from < to).then(|| (from..=to).skip(1).map(|c| format!("{whole}{c}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_ids_and_nothing_that_only_looks_like_one() {
        assert_eq!(all("ABC-02 (ABC-V9a), `ABC-T1`; ABC-10's"), ["ABC-02", "ABC-V9a", "ABC-T1", "ABC-10"]);
        assert!(all("ABC-M9 ABC-Q7 XABC-02 A-ABC-02 ABC-2x3 X-05 ABC- ABC-2abc").is_empty());
        assert_eq!(leading_model("STR-M2)"), Some("STR-M2"));
        assert_eq!(leading_model("STR-V2"), None);
    }

    #[test]
    fn reads_the_short_forms_of_a_first_cell() {
        let ids = |cell| listed(cell).unwrap().unwrap();
        assert_eq!(ids("ABC-V2a, b"), ["ABC-V2a", "ABC-V2b"]);
        assert_eq!(ids("**ABC-V3, V4**"), ["ABC-V3", "ABC-V4"]);
        assert_eq!(ids("ABC-V16an, bn"), ["ABC-V16an", "ABC-V16bn"]);
        assert_eq!(ids("ABC-V1 and ABC-V2"), ["ABC-V1", "ABC-V2"]);
        assert_eq!(ids("ABC-V9a–c, e"), ["ABC-V9a", "ABC-V9b", "ABC-V9c", "ABC-V9e"]);
        assert!(listed("Finch 1").is_none());
        for lost in ["ABC-V3 to V5", "ABC-V3–V5", "ABC-V3a–", "ABC-V3c–a", "ABC-V3 (see text)"] {
            assert!(listed(lost).unwrap().is_err(), "{lost}");
        }
    }

    #[test]
    fn a_whole_id_means_its_parts() {
        assert!(means("ABC-V9", "ABC-V9a") && means("ABC-V9a", "ABC-V9a"));
        assert!(!means("ABC-V9a", "ABC-V9ab") && !means("ABC-V9", "ABC-V91") && !means("ABC-V9a", "ABC-V9"));
    }
}
