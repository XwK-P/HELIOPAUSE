//! TCH-08: no step says what to do, and none says how somebody did (docs/design/teaching/03, section 3.1).

use conformance_register::report;
use conformance_stand::doc::Page;
use conformance_stand::found::Found;
use conformance_stand::pack::base;
use conformance_stand::words::{chance, found as words_in, judgment, listed};

const STEPS: &str = "docs/design/teaching/03-what-counts.md";

/// Of rule 2. A step that names a value or an act takes it from the player.
fn values() -> Vec<String> {
    let page = Page::read(STEPS).section("## 3.1 ");
    let more = listed(&page, "These words appear in none: ", true).into_iter().chain(listed(&page, "Neither do ", true));
    // The document has "holes". One hole is as much of a hint.
    more.chain(["hole".into()]).collect()
}

/// Of rule 3, which takes in both lists of REC-14.
fn merit() -> Vec<String> {
    let page = Page::read(STEPS).section("## 3.1 ");
    let first = listed(&page, "So none has a word of the lists in REC-14, which are ", true);
    for word in chance().iter().chain(&judgment()) {
        if !first.contains(word) {
            panic!("rule 3 of teaching/03, 3.1, has another list than REC-14: \"{word}\" is missing");
        }
    }
    first.into_iter().chain(listed(&page, "Nor has any ", true)).collect()
}

fn praise(found: &mut Found, of: &str, sentence: &str, merit: &[String]) {
    words_in(sentence, merit).iter().for_each(|word| found.note(format!("{of} says \"{word}\": {sentence}")));
    found.holds(!sentence.trim_end().ends_with('!'), || format!("{of} ends with an exclamation mark: {sentence}"));
}

#[test]
fn no_step_asks_for_an_act_or_judges_one() {
    let texts = &base().texts;
    if texts.steps.is_empty() || texts.terms.is_empty() {
        panic!("the pack has no steps or no terms");
    }
    let (values, merit) = (values(), merit());
    let mut found = Found::about("the steps");
    for step in &texts.steps {
        for sentence in [Some(&step.words), step.words_without_strips.as_ref(), step.asked.as_ref()].into_iter().flat_map(Option::into_iter) {
            words_in(sentence, &values).iter().for_each(|word| found.note(format!("{} says \"{word}\": {sentence}", step.id)));
            praise(&mut found, &step.id, sentence, &merit);
        }
    }
    report("TCH-08", "words of both lists in the sentences of the steps", found.count());

    let mut found = Found::about("the terms");
    texts.terms.iter().for_each(|term| praise(&mut found, &term.name, &term.words, &merit));
    report("TCH-08", "words of the list of rule 3 in the sentences of the terms", found.count());
}
