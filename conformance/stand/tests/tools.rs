//! That the readers of documents, numbers and words do what the other tests take for granted. These report nothing.

use conformance_stand::doc::Page;
use conformance_stand::measure::{Exact, Measure, range};
use conformance_stand::words::{chance, has, judgment, listed};

fn must(so: bool, what: &str) {
    if !so {
        panic!("{what}");
    }
}

#[test]
fn counts_whole_steps_without_rounding() {
    let steps = |value: &str, step: &str| Measure::read(value).si.over(Measure::read(step).si);
    must(steps("240 mm", "0.1 mm") == Some(2400) && steps("0.24 m", "0.1 mm") == Some(2400), "240 mm are 2,400 steps");
    must(steps("5,000,000 kg", "1 kg") == Some(5_000_000), "commas belong to a number");
    must(steps("−0.10", "0.01") == Some(-10) && steps("0", "0.01") == Some(0), "a number may be below zero, or zero");
    must(steps("2.55 mm", "0.1 mm").is_none(), "half a step is none");
    must(Exact::read("1.").is_some() && Exact::read("auto").is_none() && Exact::read("").is_none(), "a word is no number");
}

#[test]
fn a_range_has_its_unit_at_both_ends() {
    let is = |text: &str, low: &str, high: &str| must(range(text) == [Measure::read(low), Measure::read(high)], text);
    is("3 to 400 bar", "3 bar", "400 bar");
    is("0.40 to 1.07 of the rated chamber pressure", "0.40", "1.07");
    is("0 to 5,000,000 kg in steps of 1 kg, and never over", "0 kg", "5000000 kg");
    is("5 mm to 1.5 m", "5 mm", "1500 mm");
}

#[test]
fn finds_words_and_not_parts_of_words() {
    must(has("It scores you.", "score") && has("Two PROBABILITIES.", "probability") && has("ranked", "rank"), "forms of a word count");
    must(!has("A crank, and a rated lives.", "rank") && !has("Give back {rank}.", "rank") && !has("rated", "rating"), "parts of a word don't");
    must(has("Well done!", "well done") && !has("the run moves it", "move it"), "several words count as they stand");
    must(has("Two success rates.", "success rate"), "and with an s");
}

#[test]
fn reads_the_lists_of_words() {
    must(chance().len() == 9 && chance()[0] == "chance" && chance()[8] == "success rate", "the first list of REC-14 has nine words");
    must(judgment() == ["correct", "wrong", "mistake", "well done", "blame", "fault of"], "the second has six");
    let page = Page::read("docs/design/teaching/03-what-counts.md").section("## 3.1 ");
    let values = listed(&page, "These words appear in none: ", true);
    must(values.len() == 7 && values[3] == "70 s" && values[6] == "holes", "rule 2 begins with seven");
}

#[test]
fn reads_units_by_the_grammar() {
    let same = |a: &str, b: &str| must(Measure::in_a_file(a).is_some() && Measure::in_a_file(a) == Measure::in_a_file(b), &format!("{a} is {b}"));
    same("0.5 m/s", "50 cm/s");
    same("0.1 kg/s", "100 g/s");
    same("0.01 s", "10 ms");
    same("2 kN", "2000 kg*m/s^2");
    same("1.05 bar", "105 kPa");
    must(Measure::in_a_file("900 m") != Measure::in_a_file("900 K") && Measure::in_a_file("1 min") != Measure::in_a_file("1 m"), "units differ");
    must(Measure::in_a_file("3 furlong").is_none() && Measure::in_a_file("3 kkg").is_none(), "no such unit");
    must(Measure::read("100 g").si == Measure::read("980.665 m/s^2").si, "in a document g is that of gravity");
}

#[test]
fn reads_a_section_and_no_other() {
    let page = Page::read("docs/design/articles/03-liquid-engine.md").section("## 3.3 ");
    must(page.table("Id").rows.len() == 14 && page.tables().len() == 2, "3.3 has two tables, and the first has 14 rows");
}
