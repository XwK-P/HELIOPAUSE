//! The file of one machine: a line for each answer, with a tab between flight, moment, question and answer. `diff` can
//! compare two of them as well.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;
use std::io::Read;
use std::path::Path;

use serde_json::Value;

const FIRST: &str = "same-bits 1";
/// Ours have about 10 MB.
const LARGEST: u64 = 100_000_000;
/// So much of a name or a refusal is shown.
const SHOWN: usize = 200;
/// The only thing that `helio` may refuse to a flight: where a craft is that hit something.
const GONE: &str = r#"{"error":"The craft is gone."}"#;

/// What was asked: which flight, at which moment of it, and what.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Question {
    pub flight: String,
    pub moment: String,
    pub what: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub to: Question,
    /// As text with every digit. Only the same text is the same answer.
    pub is: String,
}

impl Answer {
    pub fn new(flight: &str, moment: &str, what: &str, is: String) -> Answer {
        Answer { to: Question { flight: flight.into(), moment: moment.into(), what: what.into() }, is }
    }
}

pub struct Sheet {
    /// Who wrote it: its name, system, processor, compiler, profile and commit.
    pub about: BTreeMap<String, String>,
    pub answers: Vec<Answer>,
}

impl Sheet {
    /// What the machine flew. Not `unknown`, and nothing with changes that no commit has.
    pub fn commit(&self) -> Option<&str> {
        self.about.get("commit").map(String::as_str).filter(|name| name.len() == 40 && name.chars().all(|c| c.is_ascii_hexdigit()))
    }

    pub fn text(&self) -> Result<String, String> {
        let mut text = format!("{FIRST}\n");
        let mut line = |parts: &[&str]| {
            let parts: Vec<String> = parts.iter().map(|part| one_line(part)).collect();
            writeln!(text, "{}", parts.join("\t")).map_err(|e| e.to_string())
        };
        self.about.iter().try_for_each(|(key, value)| line(&[key, value]))?;
        self.answers.iter().try_for_each(|answer| line(&[&answer.to.flight, &answer.to.moment, &answer.to.what, &answer.is]))?;
        line(&["end", &self.answers.len().to_string()])?;
        // What we write we can read.
        Sheet::from_text(&text).map(|_| text)
    }

    /// Reads a file that another machine handed over. It may hold anything.
    pub fn read(path: &Path) -> Result<Sheet, String> {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        let size = file.take(LARGEST + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())? as u64;
        if size == LARGEST + 1 {
            return Err(format!("it is larger than {LARGEST} bytes"));
        }
        Sheet::from_text(&String::from_utf8(bytes).map_err(|_| "it is no text")?)
    }

    pub fn from_text(text: &str) -> Result<Sheet, String> {
        let mut sheet = Sheet { about: BTreeMap::new(), answers: Vec::new() };
        let mut asked = HashSet::new();
        let whole = text.strip_suffix('\n').ok_or("its last line has no end")?;
        let mut lines = whole.split('\n').enumerate();
        if lines.next().map(|(_, line)| line) != Some(FIRST) {
            return Err(format!("it doesn't begin with \"{FIRST}\""));
        }
        while let Some((above, line)) = lines.next() {
            let at = format!("line {}", above + 1);
            if !is_ours(line) {
                return Err(format!("{at} holds signs that ours never have"));
            }
            match line.split('\t').collect::<Vec<_>>()[..] {
                ["end", count] => {
                    let is_whole = count == sheet.answers.len().to_string() && lines.next().is_none() && !sheet.answers.is_empty();
                    if !is_whole {
                        return Err(format!("{at} is its end, and there are {} answers", sheet.answers.len()));
                    }
                    return sheet.answers.chunk_by(|a, b| a.to.flight == b.to.flight).try_for_each(has_no_refusal).map(|()| sheet);
                }
                [key, value] => {
                    if sheet.about.insert(key.into(), value.into()).is_some() {
                        return Err(format!("{at} says again what was said before"));
                    }
                }
                [flight, moment, what, is] => {
                    let answer = Answer::new(flight, moment, what, is.into());
                    if !asked.insert(answer.to.clone()) {
                        return Err(format!("{at} answers again what was answered before"));
                    }
                    sheet.answers.push(answer);
                }
                _ => return Err(format!("{at} is none of ours")),
            }
        }
        Err("it was cut off, or it holds nothing".into())
    }
}

/// Machines that all refuse a question agree, and nothing was calculated. So a refusal is no answer, unless the craft hit
/// something before.
fn has_no_refusal(flight: &[Answer]) -> Result<(), String> {
    let number = |value: &Value, key: &str| value.get(key).and_then(Value::as_i64);
    // not a limit: what can't be read holds neither a clock nor an impact, and then nothing may be refused
    let of = |answer: &Answer| serde_json::from_str::<Value>(&answer.is).unwrap_or_default();
    let events = flight.iter().rfind(|answer| answer.to.what == "events").map(of);
    let events = events.as_ref().and_then(|events| events["events"].as_array());
    // not a limit: the same
    let hit = events.into_iter().flatten().find(|event| event["kind"] == "impact").and_then(|event| number(event, "at"));
    let mut clock = None;
    for answer in flight {
        if answer.to.what == "clock" {
            clock = number(&of(answer), "clock");
        }
        // not a limit: which of two times comes first
        let is_gone = hit.is_some() && hit <= clock && answer.is == GONE;
        if answer.is.contains(r#""error""#) && !is_gone {
            let [flight, moment, what, is] = [&answer.to.flight, &answer.to.moment, &answer.to.what, &answer.is].map(|text| shown(text));
            return Err(format!("{flight}, {moment}, {what} was refused: {is}"));
        }
    }
    Ok(())
}

/// What another machine wrote, or how its folder is called, in one line that is short and gives no orders.
pub fn shown(text: &str) -> String {
    one_line(&text.chars().take(SHOWN).collect::<String>())
}

/// Our own text without what would end a line, a column or the trust of whoever reads it.
fn one_line(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().replace("::", ": :").replace("##[", "# #[")
}

/// GitHub's machines obey a line of a test's output that holds `::` or `##[` at the right place. No sheet may give orders.
fn is_ours(line: &str) -> bool {
    line.chars().all(|c| c == '\t' || !c.is_control()) && !line.contains("::") && !line.contains("##[")
}
