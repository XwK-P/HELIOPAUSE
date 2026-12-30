//! REC-14: nothing is said of a Call, and no text of the pack speaks of chance or of merit.

use conformance_register::report;
use conformance_stand::found::Found;
use conformance_stand::pack::base;
use conformance_stand::words::{CHANCE, JUDGMENT, found as words_in, has};
use helio_content::Texts;
use helio_record::{CallKind, CallQuantity, Phrase, Quantity, Said};

/// Called, and half of the band's width, in SI units: 16 bar and 0.3 bar, or 59 s and 1 s.
fn example(quantity: CallQuantity) -> Option<(f64, f64, Quantity)> {
    match quantity.kind() {
        CallKind::Value if quantity == CallQuantity::RunsAt => Some((16.0e5, 0.3e5, Quantity::PRESSURE)),
        CallKind::Time if quantity == CallQuantity::StopsAfter => Some((59.0, 1.0, Quantity::TIME)),
        _ => None,
    }
}

/// The sentence with every number and its sign made alike, so that only its words are left.
fn without_figures(sentence: &str) -> String {
    let mut left = String::new();
    for c in sentence.chars() {
        let figure = c.is_ascii_digit() || (left.ends_with('#') && [',', '\u{2009}', '\u{202f}'].contains(&c));
        if !figure {
            left.push(c);
        } else if !left.ends_with('#') {
            left.push('#');
        }
    }
    let left = left.replace("#.#", "#");
    ["+#", "-#", "−#", "±#"].iter().fold(left, |left, signed| left.replace(signed, "#"))
}

fn call(texts: &Texts, quantity: CallQuantity, gap: f64) -> Result<String, String> {
    let (called, _, kind) = example(quantity).expect("only the two of the Stand are asked");
    let said = |value| Said::Quantity(value, kind);
    let phrase = Phrase::new(&format!("call.{}", quantity.id())).with("called", said(called)).with("measured", said(called + gap)).with("gap", said(gap));
    texts.say(&phrase).map_err(|why| format!("{why:?}"))
}

#[test]
fn a_call_is_told_in_the_same_words_whatever_the_gap() {
    let texts = &base().texts;
    let mut found = Found::about("the sentence of a Call");
    let printed = [
        (CallQuantity::RunsAt, -0.2e5, "Called 16.0 bar. Ran at 15.8 bar. Gap −0.2 bar."),
        (CallQuantity::StopsAfter, 0.1, "Called 59.0 s. Stopped after 59.1 s. Gap +0.1 s."),
    ];
    for (quantity, gap, words) in printed {
        let id = quantity.id();
        found.same(&format!("{id} as in the Record, 2.4"), &call(texts, quantity, gap), &Ok(words.to_owned()));
        let half = example(quantity).expect("it has an example").1;
        let gaps = [0.0, half / 2.0, -half / 2.0, 10.0 * half, -10.0 * half];
        let said: Vec<String> = gaps.iter().map(|gap| call(texts, quantity, *gap).map_or_else(|why| why, |said| without_figures(&said))).collect();
        for (gap, words) in gaps.iter().zip(&said) {
            found.holds(*words == without_figures(printed_for(quantity, &printed)), || format!("{id} with a gap of {gap} says: {words}"));
        }
    }
    // A second sentence for a large gap would need a key of its own.
    for (key, words) in texts.words.iter().filter(|(key, _)| key.starts_with("call.")) {
        let known = CallQuantity::ALL.iter().any(|quantity| *key == format!("call.{}", quantity.id()));
        found.holds(known || !has(words, "gap"), || format!("{key} speaks of a gap and belongs to no quantity: {words}"));
    }
    report("REC-14", "sentences of a Call that differ by more than figures", found.count());
}

fn printed_for<'a>(quantity: CallQuantity, printed: &[(CallQuantity, f64, &'a str)]) -> &'a str {
    printed.iter().find(|(of, ..)| *of == quantity).map(|(.., words)| *words).expect("both have a printed sentence")
}

/// Where the texts of Calls and of what people did stand (docs/tech/10, section 5). The types of event are those of the log in which
/// somebody chooses, orders or answers.
const PEOPLE: &[&str] = &[
    "call.",
    "action.",
    "order.",
    "choice.",
    "result.",
    "count.",
    "gate.",
    "trace.decision",
    "trace.command",
    "trace.abort",
    "trace.gate",
    "trace.ground-work",
];

#[test]
fn no_text_speaks_of_chance_or_merit() {
    let content = base();
    let texts = &content.texts;
    let mut all: Vec<(String, &str)> = texts.words.iter().map(|(key, words)| (key.clone(), words.as_str())).collect();
    for step in &texts.steps {
        let more = [step.words_without_strips.as_deref(), step.asked.as_deref()].into_iter().flat_map(Option::into_iter);
        all.extend(std::iter::once(step.words.as_str()).chain(more).map(|words| (format!("step {}", step.id), words)));
    }
    all.extend(texts.terms.iter().map(|term| (format!("term {}", term.name), term.words.as_str())));
    for (id, text) in &content.procedures {
        // What stands in quotation marks is shown to the player. The rest is the language.
        all.extend(text.lines().flat_map(|line| line.split('"').skip(1).step_by(2)).map(|words| (id.clone(), words)));
    }
    if texts.words.is_empty() || content.procedures.is_empty() {
        panic!("the pack has no sentences or no Procedures");
    }
    let mut found = Found::about("the texts");
    for (of, words) in &all {
        words_in(words, CHANCE).iter().for_each(|word| found.note(format!("{of} says \"{word}\": {words}")));
    }
    report("REC-14", "texts with a word of chance or of merit", found.count());

    let mut found = Found::about("the texts of Calls and of what people did");
    let mut counted = 0;
    for (of, words) in all.iter().filter(|(of, _)| PEOPLE.iter().any(|group| of.starts_with(group))) {
        counted += 1;
        words_in(words, JUDGMENT).iter().for_each(|word| found.note(format!("{of} says \"{word}\": {words}")));
    }
    if counted == 0 {
        panic!("the pack has no text of a Call or of what people did");
    }
    report("REC-14", "texts of Calls and of what people did with a word of judgment", found.count());
}
