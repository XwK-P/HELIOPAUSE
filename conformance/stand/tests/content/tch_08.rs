//! TCH-08: no step says what to do, and none says how somebody did (docs/design/teaching/03, section 3.1).

use conformance_register::report;
use conformance_stand::found::Found;
use conformance_stand::pack::base;
use conformance_stand::words::{CHANCE, JUDGMENT, found as words_in, has};

/// Of rule 2. A step that names a value or an act takes it from the player.
const VALUES: &[&str] = &[
    "throttle",
    "igniter",
    "duration",
    "70 s",
    "tank pressure",
    "steel",
    "hole",
    "holes",
    "move the Call",
    "move it",
    "change",
    "again and",
    "fire again",
    "guess",
    "predict",
];
/// Of rule 3, beside the two lists of REC-14.
const PRAISE: &[&str] = &["must", "should", "easy", "try again", "congratulations"];

fn praise(found: &mut Found, of: &str, sentence: &str) {
    for list in [CHANCE, JUDGMENT, PRAISE] {
        words_in(sentence, list).iter().for_each(|word| found.note(format!("{of} says \"{word}\": {sentence}")));
    }
    found.holds(!sentence.trim_end().ends_with('!'), || format!("{of} ends with an exclamation mark: {sentence}"));
}

#[test]
fn no_step_asks_for_an_act_or_judges_one() {
    let texts = &base().texts;
    if texts.steps.is_empty() || texts.terms.is_empty() {
        panic!("the pack has no steps or no terms");
    }
    let mut found = Found::about("the steps");
    for step in &texts.steps {
        for sentence in [Some(&step.words), step.words_without_strips.as_ref(), step.asked.as_ref()].into_iter().flat_map(Option::into_iter) {
            for word in VALUES.iter().filter(|word| has(sentence, word)) {
                found.note(format!("{} says \"{word}\": {sentence}", step.id));
            }
            praise(&mut found, &step.id, sentence);
        }
    }
    report("TCH-08", "words of both lists in the sentences of the steps", found.count());

    let mut found = Found::about("the terms");
    texts.terms.iter().for_each(|term| praise(&mut found, &term.name, &term.words));
    report("TCH-08", "words of the list of rule 3 in the sentences of the terms", found.count());
}
