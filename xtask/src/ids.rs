//! Finding check ids such as `TST-02`, `ORB-V9a` or `ESC-T1` in text.

/// A check id at the start of `text`: three capitals, a hyphen, perhaps V or T, digits, at most two small letters, and perhaps
/// a capital, as in `ADV-V4eC`.
pub fn leading(text: &str) -> Option<&str> {
    numbered(text, |kind| kind.is_empty() || kind == "V" || kind == "T")
}

/// A model id, such as `STR-M2`, at the start of `text`.
pub fn leading_model(text: &str) -> Option<&str> {
    numbered(text, |kind| kind == "M")
}

/// Whether `text` is an id with a letter that no check has, such as `THP-Q7` for a question.
pub fn is_of_another_kind(text: &str) -> bool {
    numbered(text, |kind| kind.len() == 1 && kind != "V" && kind != "T").is_some()
}

fn numbered(text: &str, kind: impl Fn(&str) -> bool) -> Option<&str> {
    let b = text.as_bytes();
    let run = |from: usize, is: fn(&u8) -> bool| b[from.min(b.len())..].iter().take_while(|c| is(c)).count();
    if run(0, u8::is_ascii_uppercase) != 3 || b.get(3) != Some(&b'-') {
        return None;
    }
    let digits = 4 + run(4, u8::is_ascii_uppercase);
    let letters = digits + run(digits, u8::is_ascii_digit);
    let small = letters + run(letters, u8::is_ascii_lowercase);
    let end = small + run(small, u8::is_ascii_uppercase);
    let ends = text[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
    (kind(&text[4..digits]) && letters > digits && small - letters <= 2 && end - small <= 1 && ends).then(|| &text[..end])
}

/// Whether `text` starts as somebody writes a check id who doesn't know its form: `ORB-V3-1`, `Orb-V3`, `ORB V3` or `ORB–3`.
fn meant(text: &str) -> bool {
    let end = text.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(text.len());
    let (subject, rest) = text.split_at(end);
    let Some(rest) = rest.strip_prefix(['-', '–', '—', '‑', '−', ' ']) else { return false };
    let number = rest.strip_prefix(['V', 'v', 'T', 't']);
    let known = number.is_some() || subject.len() == 3 && subject.bytes().all(|b| b.is_ascii_uppercase()) && !text.contains(' ');
    (2..=5).contains(&subject.len()) && known && number.unwrap_or(rest).starts_with(|c: char| c.is_ascii_digit())
}

/// Every check id in a text.
pub fn all(text: &str) -> Vec<&str> {
    let starts = text.char_indices().filter(|(i, c)| {
        let before = text[..*i].chars().next_back();
        c.is_ascii_uppercase() && before.is_none_or(|b| !b.is_alphanumeric() && b != '-')
    });
    starts.filter_map(|(i, _)| leading(&text[i..])).collect()
}

/// Whether an id is surely one of our checks: `ORB-V3` or `ART-01`, with which every subject starts. `STS-107` is a flight,
/// and `GLO-30` a set of data.
pub fn ours(id: &str) -> bool {
    !area(id).ends_with('-') || id.contains("-0")
}

/// The part ids of one subject share: `ORB-V` of `ORB-V9a`.
pub fn area(id: &str) -> &str {
    id.trim_end_matches(|c: char| c.is_ascii_alphabetic()).trim_end_matches(|c: char| c.is_ascii_digit())
}

/// Whether `name` means `id`: the id itself, `ORB-V9` for its part `ORB-V9a`, or `ADV-V4e` for its part `ADV-V4eC`.
pub fn means(name: &str, id: &str) -> bool {
    let Some(rest) = id.strip_prefix(name) else { return false };
    match name.bytes().last() {
        _ if rest.is_empty() => true,
        Some(b'0'..=b'9') => rest.bytes().all(|b| b.is_ascii_alphabetic()),
        Some(b'a'..=b'z') => rest.bytes().all(|b| b.is_ascii_uppercase()),
        _ => false,
    }
}

/// The ids in the first cell of a table row: `ORB-V2a, b`, `PRP-V3, V4`, `SWX-V9a–d`. None if it holds none. An error if
/// it starts with one and goes on with something else, or with what was meant to be one, because an id must not be lost
/// in silence.
pub fn listed(cell: &str) -> Option<Result<Vec<String>, String>> {
    let cell = cell.replace(['*', '`'], "");
    if leading(&cell).is_none() {
        return meant(&cell).then_some(Err(cell));
    }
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

/// `b` after `ORB-V2a` is `ORB-V2b`, `N` after `ADV-V4eC` is `ADV-V4eN`, and `V4` after `PRP-V3` is `PRP-V4`.
fn in_full(part: &str, before: Option<&String>) -> String {
    let Some(before) = before.filter(|_| leading(part) != Some(part)) else { return part.to_owned() };
    let capital = |b: &str| b.ends_with(|c: char| c.is_ascii_uppercase());
    if part.len() <= 2 && part.bytes().all(|b| b.is_ascii_lowercase()) && !capital(before) {
        return format!("{}{part}", before.trim_end_matches(|c: char| c.is_ascii_lowercase()));
    }
    if part.len() == 1 && capital(part) && capital(before) {
        return format!("{}{part}", &before[..before.len() - 1]);
    }
    // `4` after `PRP-V3` could be `PRP-4` or `PRP-V4`.
    let lettered = |text: &str| text.starts_with(|c: char| c.is_ascii_uppercase());
    if lettered(&before[4..]) && !lettered(part) { part.to_owned() } else { format!("{}-{part}", &before[..3]) }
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
        assert!(all("ABC-M9 ABC-Q7 XABC-02 A-ABC-02 ABC-2x3 X-05 ABC- ABC-2abc ABC-2CN").is_empty());
        assert_eq!([area("ABC-V9a"), area("ABC-V4eC"), area("ABC-02")], ["ABC-V", "ABC-V", "ABC-"]);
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
        assert_eq!(ids("ABC-V4eC, ABC-V4eN, O"), ["ABC-V4eC", "ABC-V4eN", "ABC-V4eO"]);
        assert_eq!(ids("ABC-V10C, N"), ["ABC-V10C", "ABC-V10N"]);
        assert_eq!(ids("ABC-01, 02"), ["ABC-01", "ABC-02"]);
        for other in ["Finch 1", "ABC-M2", "ABC-F2a", "RS-25", "Ti-6Al", "STAR 3", "3 V2"] {
            assert!(listed(other).is_none(), "{other}");
        }
        for lost in ["ABC-V3 to V5", "ABC-V3–V5", "ABC-V3a–", "ABC-V3c–a", "ABC-V3 (see text)", "ABC-V3a, N", "ABC-V3N, a", "ABC-V3, 4", "ABC-V3 and 4"] {
            assert!(listed(lost).unwrap().is_err(), "{lost}");
        }
        for lost in ["ABC-V3CN", "ABC-V3abc", "ABC-V3a1", "Abc-V3", "ABC-v3", "ABC V3", "ABC–V3", "ABCD-V3", "ABC-3x1"] {
            assert!(listed(lost).unwrap().is_err(), "{lost}");
        }
    }

    #[test]
    fn a_whole_id_means_its_parts() {
        assert!(means("ABC-V9", "ABC-V9a") && means("ABC-V9a", "ABC-V9a"));
        assert!(means("ABC-V9", "ABC-V9aC") && means("ABC-V9a", "ABC-V9aC") && means("ABC-V9", "ABC-V9C"));
        assert!(!means("ABC-V9a", "ABC-V9ab") && !means("ABC-V9", "ABC-V91") && !means("ABC-V9a", "ABC-V9") && !means("ABC-V9C", "ABC-V9CN"));
    }
}
