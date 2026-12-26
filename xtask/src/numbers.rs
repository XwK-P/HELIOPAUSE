//! Reading numbers as the documents write them: `4,679`, `−1.3916`, `6.5 × 10⁻⁵`, `1e−3`, `three`.

const WORDS: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
const RAISED: [char; 11] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹', '⁻'];

/// The number a text starts with, and what follows it.
pub fn leading(text: &str) -> Option<(f64, &str)> {
    let (sign, rest) = match text.strip_prefix(['-', '−', '+']) {
        Some(rest) if text.starts_with('+') => (1.0, rest),
        Some(rest) => (-1.0, rest),
        None => (1.0, text),
    };
    let (plain, rest) = digits(rest)?;
    let mut value: f64 = plain.parse().ok()?;
    if value == 10.0
        && let Some((power, rest)) = raised(rest)
    {
        return Some((sign * 10f64.powi(power), rest));
    }
    if let Some((power, after)) = exponent(rest) {
        value = format!("{plain}e{power}").parse().ok()?;
        return Some((sign * value, after));
    }
    Some((sign * value, rest))
}

/// Digits with thousands commas and a decimal point, without the commas.
fn digits(text: &str) -> Option<(String, &str)> {
    let b = text.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    if !digit(0) {
        return None;
    }
    let (mut plain, mut i, mut point) = (String::new(), 0, false);
    loop {
        if digit(i) {
            plain.push(b[i] as char);
        } else if b.get(i) == Some(&b'.') && !point && digit(i + 1) {
            plain.push('.');
            point = true;
        } else if !(b.get(i) == Some(&b',') && !point && (1..4).all(|k| digit(i + k)) && !digit(i + 4)) {
            return Some((plain, &text[i..]));
        }
        i += 1;
    }
}

/// ` × 10⁻⁵` or `e−5`.
fn exponent(text: &str) -> Option<(i32, &str)> {
    if let Some(rest) = text.trim_start().strip_prefix(['×', 'x']).and_then(|r| r.trim_start().strip_prefix("10")) {
        return raised(rest);
    }
    let rest = text.strip_prefix(['e', 'E'])?;
    let (minus, rest) = rest.strip_prefix(['-', '−']).map_or((false, rest), |r| (true, r));
    let end = rest.bytes().take_while(u8::is_ascii_digit).count();
    let power: i32 = rest[..end].parse().ok()?;
    Some((if minus { -power } else { power }, &rest[end..]))
}

fn raised(text: &str) -> Option<(i32, &str)> {
    let end = text.find(|c| !RAISED.contains(&c)).unwrap_or(text.len());
    let plain: String = text[..end].chars().map(|c| if c == '⁻' { '-' } else { char::from(b'0' + index(c)) }).collect();
    plain.parse().ok().map(|power| (power, &text[end..]))
}

fn index(raised: char) -> u8 {
    RAISED.iter().position(|r| *r == raised).unwrap_or(0) as u8
}

/// What follows `factor`, `Factor of` or `A factor of`.
pub fn factor(text: &str) -> Option<&str> {
    let after = |words: &str| text.split_at_checked(words.len()).filter(|(start, _)| start.eq_ignore_ascii_case(words)).map(|(_, rest)| rest);
    ["a factor of ", "factor of ", "factor "].into_iter().find_map(after)
}

/// Every number in a text.
pub fn all(text: &str) -> Vec<f64> {
    marked(text).into_iter().map(|(n, _)| n).collect()
}

/// Every number in a text, and whether it is a percentage, as both are in `15, 30%`.
pub fn marked(text: &str) -> Vec<(f64, bool)> {
    let mut found = Vec::new();
    // Where a list of numbers that may share a percent sign starts, and where its last number ends.
    let (mut list, mut before) = (0, 0);
    for (value, start, end) in places(text) {
        let joined = [",", "/", "–", "-", "to", "and", "or", ", ±", ", −"].contains(&text[before..start].trim());
        if !joined {
            list = found.len();
        }
        let percent = text[end..].trim_start().starts_with('%') || text[end..].trim_start().starts_with("percent");
        found.push((value, percent));
        if percent {
            found[list..].iter_mut().for_each(|(_, is)| *is = true);
        }
        before = end;
    }
    let words: Vec<String> = text.split(|c: char| !c.is_alphabetic()).map(str::to_lowercase).collect();
    let percent = |i: usize| words.get(i + 1).is_some_and(|w| w == "percent");
    found.extend(words.iter().enumerate().filter_map(|(i, w)| Some((WORDS.iter().position(|n| n == w)? as f64, percent(i)))));
    found
}

/// Every number written in digits, with what follows it.
pub fn followed(text: &str) -> Vec<(f64, &str)> {
    places(text).into_iter().map(|(value, _, end)| (value, &text[end..])).collect()
}

/// Every number written in digits, with its first byte and the one after its last. A hyphen is a minus unless it follows a
/// letter or a digit, as in `3-5`.
fn places(text: &str) -> Vec<(f64, usize, usize)> {
    let mut found = Vec::new();
    let (mut rest, mut before, mut earlier) = (text, ' ', ' ');
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_digit()
            && !before.is_alphanumeric()
            && let Some((value, after)) = leading(rest)
        {
            let minus = matches!(before, '-' | '−') && !earlier.is_alphanumeric();
            found.push((if minus { -value } else { value }, text.len() - rest.len(), text.len() - after.len()));
            before = '0';
            rest = after;
            continue;
        }
        (earlier, before) = (before, c);
        rest = &rest[c.len_utf8()..];
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_documents_write() {
        for (text, value) in [
            ("4,679 km", 4679.0),
            ("1,234,567", 1_234_567.0),
            ("−1.3916", -1.3916),
            ("6.5 × 10⁻⁵ K", 6.5e-5),
            ("10⁻⁹", 1e-9),
            ("1.8410e−2", 1.841e-2),
            ("10 m", 10.0),
            ("0.5%", 0.5),
        ] {
            assert_eq!(leading(text).unwrap().0, value, "{text}");
        }
        assert_eq!(all("At 3 to 4 stops, within 5%, three flashes. ORB-V9 and F1"), [3.0, 4.0, 5.0, 3.0]);
        assert_eq!(all("1, 4 and 16 threads"), [1.0, 4.0, 16.0]);
        assert_eq!(marked("5%, 6 %, 7 m, two percent"), [(5.0, true), (6.0, true), (7.0, false), (2.0, true)]);
        assert_eq!(marked("9, 15 or 30%"), [(9.0, true), (15.0, true), (30.0, true)]);
        assert_eq!(marked("9 m, 5 to 7 kg, 3%"), [(9.0, false), (5.0, false), (7.0, false), (3.0, true)]);
        assert_eq!(all("−1.5 to -2, 3-5, 3−5, ±6 | -7"), [-1.5, -2.0, 3.0, 5.0, 3.0, 5.0, 6.0, -7.0]);
    }
}
