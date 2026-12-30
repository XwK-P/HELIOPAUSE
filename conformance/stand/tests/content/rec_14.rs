//! REC-14: nothing is said of a Call, and no text of the pack speaks of chance or of merit.

use conformance_register::report;
use conformance_stand::found::Found;
use conformance_stand::pack::base;
use conformance_stand::words::{chance, found as words_in, has, judgment};
use helio_content::Texts;
use helio_record::{CallQuantity, Phrase, Quantity, Said};

/// A Call as the documents print it: what is called, half of its band's width, its unit in SI, and the sentence in which three figures
/// take their places.
struct Printed {
    quantity: CallQuantity,
    called: f64,
    half: f64,
    kind: (f64, Quantity),
    words: [&'static str; 4],
}

/// The Record, 2.4 and 1.1: "Called 16.0 bar. Ran at 15.8 bar. Gap −0.2 bar." and "Called 59.0 s. Stopped after 59.1 s. Gap +0.1 s."
const PRINTED: [Printed; 2] = [
    Printed {
        quantity: CallQuantity::RunsAt,
        called: 16.0,
        half: 0.3,
        kind: (1e5, Quantity::PRESSURE),
        words: ["Called ", " bar. Ran at ", " bar. Gap ", " bar."],
    },
    Printed {
        quantity: CallQuantity::StopsAfter,
        called: 59.0,
        half: 1.0,
        kind: (1.0, Quantity::TIME),
        words: ["Called ", " s. Stopped after ", " s. Gap ", " s."],
    },
];

/// One decimal (the Record, 2.4), "−" for a minus, and no sign for a number that is shown as 0 (docs/tech/10, section 5).
fn figure(number: f64, plus: &str) -> String {
    match format!("{number:.1}") {
        zero if ["0.0", "-0.0"].contains(&zero.as_str()) => "0.0".into(),
        said => said.strip_prefix('-').map_or_else(|| format!("{plus}{said}"), |less| format!("−{less}")),
    }
}

impl Printed {
    /// What the pack says for a gap.
    fn says(&self, texts: &Texts, gap: f64) -> String {
        let said = |value: f64| Said::Quantity(value * self.kind.0, self.kind.1);
        let phrase = Phrase::new(&format!("call.{}", self.quantity.id()));
        let phrase = phrase.with("called", said(self.called)).with("measured", said(self.called + gap)).with("gap", said(gap));
        texts.say(&phrase).unwrap_or_else(|why| format!("nothing: {why:?}"))
    }

    fn should_say(&self, gap: f64) -> String {
        let [first, second, third, last] = self.words;
        format!("{first}{}{second}{}{third}{}{last}", figure(self.called, ""), figure(self.called + gap, ""), figure(gap, "+"))
    }
}

#[test]
fn a_call_is_told_in_the_same_words_whatever_the_gap() {
    let texts = &base().texts;
    let mut found = Found::about("the sentence of a Call");
    for call in PRINTED {
        // None, too small to show, and from the printed one over the edge of the band to ten bands and far more.
        for size in [0.0, 0.04, 0.1, 0.2, call.half, 7.3, 20.0 * call.half, 44.4] {
            for gap in [size, -size] {
                found.same(&format!("{} with a gap of {gap}", call.quantity.id()), &call.says(texts, gap), &call.should_say(gap));
            }
        }
    }
    // A second sentence for a large gap would need a key of its own.
    for (key, words) in texts.words.iter().filter(|(key, _)| key.starts_with("call.")) {
        let known = CallQuantity::ALL.iter().any(|quantity| *key == format!("call.{}", quantity.id()));
        found.holds(known || !has(words, "gap"), || format!("{key} speaks of a gap and belongs to no quantity: {words}"));
    }
    report("REC-14", "sentences of a Call that aren't the printed one with other figures", found.count());
}

/// Where the texts of Calls and of what people did stand (docs/tech/10, section 5).
const PEOPLE: &[&str] = &["call.", "action.", "order.", "choice.", "result.", "count.", "gate.", "refused.", "do.", "done."];
/// The types of event of the log in which somebody chooses, orders or answers.
const BY_PEOPLE: &[&str] = &["trace.decision", "trace.command", "trace.abort", "trace.gate", "trace.ground-work", "trace.slip"];

fn note_words(found: &mut Found, all: &[(String, &str)], list: &[String]) {
    for (of, words) in all {
        words_in(words, list).iter().for_each(|word| found.note(format!("{of} says \"{word}\": {words}")));
    }
}

#[test]
fn no_text_speaks_of_chance_or_merit() {
    let texts = &base().texts;
    let mut all: Vec<(String, &str)> = texts.words.iter().map(|(key, words)| (key.clone(), words.as_str())).collect();
    let by_people: Vec<(String, &str)> = all.iter().filter(|(key, _)| PEOPLE.iter().chain(BY_PEOPLE).any(|group| key.starts_with(group))).cloned().collect();
    // A text under another key than docs/tech/10 gives it would pass unread.
    let missing: Vec<&&str> = PEOPLE.iter().chain(&["trace."]).filter(|group| !texts.words.keys().any(|key| key.starts_with(**group))).collect();
    if !missing.is_empty() {
        panic!("the pack has no text whose key begins with any of these: {missing:?}");
    }
    for step in &texts.steps {
        let more = [step.words_without_strips.as_deref(), step.asked.as_deref()].into_iter().flat_map(Option::into_iter);
        all.extend(std::iter::once(step.words.as_str()).chain(more).map(|words| (format!("step {}", step.id), words)));
    }
    all.extend(texts.terms.iter().map(|term| (format!("term {}", term.name), term.words.as_str())));
    let mut found = Found::about("the texts");
    note_words(&mut found, &all, &chance());
    report("REC-14", "texts with a word of chance or of merit", found.count());

    let mut found = Found::about("the texts of Calls and of what people did");
    note_words(&mut found, &by_people, &judgment());
    report("REC-14", "texts of Calls and of what people did with a word of judgment", found.count());
}

/// The supplied Procedures come with a later package than the rest of the pack, so this row turns with that one.
#[test]
fn no_procedure_speaks_of_chance_or_merit() {
    let procedures = &base().procedures;
    // What stands in quotation marks is shown to the player or said on the loop. The rest is the language.
    let quoted = |text: &'static str| text.lines().flat_map(|line| line.split('"').skip(1).step_by(2));
    let all: Vec<(String, &str)> = procedures.iter().flat_map(|(id, text)| quoted(text).map(move |words| (id.clone(), words))).collect();
    if all.is_empty() {
        panic!("the pack has no Procedure with a sentence");
    }
    let mut found = Found::about("the supplied Procedures");
    note_words(&mut found, &all, &chance());
    report("REC-14", "sentences of the supplied Procedures with a word of chance or of merit", found.count());
}
