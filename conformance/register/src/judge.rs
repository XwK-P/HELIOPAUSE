//! Whether what a test measured is what the register wants.

use crate::row::{Limit, Row, State};

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    /// As the register says it should be.
    Holds(String),
    /// Inside its limit, and the register doesn't say so yet.
    FirstPass(String),
    /// A target outside its limit, and no farther than its document says.
    FirstMiss(String),
    /// Not there yet, which a target may be.
    NotYet(String),
    /// Blocks a merge.
    Broken(String),
}

/// `values` are all reports for this row from one run. `runs_here` is false if nothing on this machine can measure it.
pub fn judge(row: &Row, values: &[f64], runs_here: bool) -> Verdict {
    let limit = match row.limit() {
        Ok(limit) => limit,
        Err(e) => return Verdict::Broken(e),
    };
    let Some(&value) = values.first() else {
        return match row.state {
            State::Target => Verdict::NotYet("not measured".into()),
            _ if !runs_here => Verdict::NotYet("not measured on this machine".into()),
            _ => Verdict::Broken("nothing measures it any more".into()),
        };
    };
    // docs/tech/07, section 2: two answers from one version are a bug.
    if let Some(other) = values.iter().find(|v| v.to_bits() != value.to_bits()) {
        return Verdict::Broken(format!("two answers from one version, {value} and {other}. Report each quantity once, such as the largest of a list"));
    }
    let said = format!("{value} {}, limit {limit}", row.unit).replace(" ,", ",");
    match (row.state, limit.holds(value)) {
        (State::Passing, true) => Verdict::Holds(said),
        (_, true) => Verdict::FirstPass(said),
        (State::Passing, false) => Verdict::Broken(said),
        (State::Target | State::Miss, false) => missed(row, limit, value, said),
    }
}

/// Judges a value outside its limit by the error that the document admits, if it admits one.
fn missed(row: &Row, limit: Limit, value: f64, said: String) -> Verdict {
    let is_miss = row.state == State::Miss;
    let Some(stated) = row.error.filter(|_| value.is_finite() && limit.distance(value).is_finite()) else {
        return if is_miss { Verdict::Broken(said) } else { Verdict::NotYet(said) };
    };
    let off = limit.error(value, stated);
    // The document rounded its error, so the measured one is rounded like it.
    let rounded = format!("{off:.*}", row.decimals).parse().unwrap_or(f64::NAN);
    let far = |error: f64| match limit {
        Limit::Percent { .. } => format!("{error:.*}%", row.decimals),
        Limit::Factor { .. } => format!("{error:.*} times", row.decimals),
        Limit::Within { .. } | Limit::Between { .. } => format!("{error:.*} {}", row.decimals, row.unit).trim_end().into(),
    };
    let (measured, admitted) = (far(off), far(stated));
    let source = if measured == admitted { "as the document states".into() } else { format!("and the document states {admitted}") };
    let said = format!("{said}, a miss of {measured}, {source}");
    match (is_miss, limit.is_worse(rounded, stated)) {
        (true, false) => Verdict::Holds(said),
        (true, true) => Verdict::Broken(said),
        (false, false) => Verdict::FirstMiss(said),
        (false, true) => Verdict::NotYet(said),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows;

    fn row(state: &str) -> Row {
        let text = format!("[[check]]\nid='A'\nquantity='q'\nexpected=10\nwithin=1\nunit='m'\nsource='s'\nvenue='component test'\n{state}");
        rows(&text).unwrap().remove(0)
    }

    fn kind(state: &str, values: &[f64]) -> &'static str {
        match judge(&row(state), values, true) {
            Verdict::Holds(_) => "holds",
            Verdict::FirstPass(_) => "first",
            Verdict::FirstMiss(_) => "first miss",
            Verdict::NotYet(_) => "not yet",
            Verdict::Broken(_) => "broken",
        }
    }

    #[test]
    fn a_target_is_held_to_the_error_that_its_document_admits() {
        let known = "state='target'\nerror=3";
        assert_eq!([kind(known, &[10.5]), kind(known, &[13.4]), kind(known, &[13.6])], ["first", "first miss", "not yet"]);
        assert_eq!([kind(known, &[]), kind(known, &[f64::NAN]), kind(known, &[f64::INFINITY])], ["not yet"; 3]);
        assert_eq!(kind(known, &[13.0, 13.1]), "broken");
    }

    /// Less than nothing is below any upper limit, and it measures nothing.
    #[test]
    fn what_is_no_number_is_no_known_miss() {
        for (limit, value) in [("at_most=5", f64::NEG_INFINITY), ("at_most=5", f64::INFINITY), ("at_least=5", f64::INFINITY), ("at_most=5", f64::NAN)] {
            let of = |state: &str| {
                let text = format!("[[check]]\nid='A'\nquantity='q'\n{limit}\nerror=1.0\nunit='m'\nsource='s'\nvenue='component test'\nstate='{state}'");
                judge(&rows(&text).unwrap()[0], &[value], true)
            };
            assert!(matches!((of("target"), of("miss")), (Verdict::NotYet(_), Verdict::Broken(_))), "{limit}: {value}");
        }
    }

    #[test]
    fn each_state_blocks_what_it_should() {
        let (target, passing, miss) = ("state='target'", "state='passing'", "state='miss'\nerror=3");
        assert_eq!([kind(target, &[10.5]), kind(target, &[12.0]), kind(target, &[])], ["first", "not yet", "not yet"]);
        assert_eq!([kind(passing, &[10.5]), kind(passing, &[12.0]), kind(passing, &[])], ["holds", "broken", "broken"]);
        assert_eq!([kind(miss, &[10.5]), kind(miss, &[13.0]), kind(miss, &[13.6])], ["first", "holds", "broken"]);
        assert_eq!([kind(target, &[10.5, 10.6]), kind(passing, &[f64::NAN]), kind(miss, &[f64::NAN])], ["broken"; 3]);
        assert_eq!(kind(passing, &[10.0, 10.0]), "holds");
        let factor = "[[check]]\nid='A'\nquantity='q'\nexpected=10\nwithin_factor=2\nunit='m'\nsource='s'\nvenue='component test'\nstate='miss'\nerror=0.2";
        let factor = rows(factor).unwrap().remove(0);
        for (value, holds) in [(2.0, true), (1.9, true), (1.4, false), (0.0, false), (-2.0, false), (50.0, true), (70.0, false)] {
            assert_eq!(matches!(judge(&factor, &[value], true), Verdict::Holds(_)), holds, "{value}");
        }
        for (limit, value, holds) in [
            ("expected=3500\nwithin_percent=5\nerror=6.9", 3257.0, true),
            ("expected=3500\nwithin_percent=5\nerror=6.9", 3256.0, false),
            ("expected=100\nwithin=5\nerror=7", 107.4, true),
            ("expected=100\nwithin=5\nerror=7.0", 107.4, false),
            ("expected=100\nwithin=5\nerror=7.0", 107.04, true),
            ("expected=100\nwithin=5\nerror=70e-1", 107.4, false),
            ("expected=100\nwithin=5\nerror=0.7e1", 107.4, true),
            ("expected=34800\nwithin_factor=3\nerror=0.27", 9250.0, true),
            ("expected=34800\nwithin_factor=3\nerror=0.27", 9200.0, false),
            ("expected=3402\nwithin_percent=30\nerror=73.4", 5900.0, true),
        ] {
            let text = format!("[[check]]\nid='A'\nquantity='q'\n{limit}\nunit='m'\nsource='s'\nvenue='component test'\nstate='miss'");
            assert_eq!(matches!(judge(&rows(&text).unwrap()[0], &[value], true), Verdict::Holds(_)), holds, "{limit}: {value}");
        }
        assert!(matches!(judge(&row(passing), &[], false), Verdict::NotYet(_)));
    }

    #[test]
    fn says_how_far_off_a_miss_is() {
        for (limit, unit, value, words) in [
            ("expected=100\nwithin_percent=5\nerror=6.9", "m", 106.9, "a miss of 6.9%, as the document states"),
            ("expected=100\nwithin_percent=5\nerror=6.9", "m", 106.0, "a miss of 6.0%, and the document states 6.9%"),
            ("expected=100\nwithin_percent=5\nerror=6.9", "m", 107.0, "a miss of 7.0%, and the document states 6.9%"),
            ("expected=100\nwithin=5\nerror=7.00", "m", 93.0, "a miss of 7.00 m, as the document states"),
            ("at_most=5\nerror=1.0", "", 6.0, "a miss of 1.0, as the document states"),
            ("expected=100\nwithin_factor=2\nerror=0.20", "m", 20.0, "a miss of 0.20 times, as the document states"),
        ] {
            let text = format!("[[check]]\nid='A'\nquantity='q'\n{limit}\nunit='{unit}'\nsource='s'\nvenue='component test'\nstate='target'");
            let (Verdict::FirstMiss(said) | Verdict::NotYet(said)) = judge(&rows(&text).unwrap()[0], &[value], true) else { panic!("{limit}: {value}") };
            assert!(said.ends_with(words), "{said}");
        }
    }
}
