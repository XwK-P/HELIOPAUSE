//! Whether what a test measured is what the register wants.

use crate::row::{Row, State};

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    /// As the register says it should be.
    Holds(String),
    /// Inside its limit, and the register doesn't say so yet.
    FirstPass(String),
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
        (State::Target, false) => Verdict::NotYet(said),
        (State::Passing, false) => Verdict::Broken(said),
        (State::Miss, false) => {
            let (now, stated) = (limit.distance(value), limit.stated(row.error.unwrap_or(0.0)));
            if now <= stated {
                Verdict::Holds(format!("{said}, a documented miss"))
            } else {
                Verdict::Broken(format!("{said}. The miss grew from {stated} to {now}"))
            }
        }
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

    #[test]
    fn each_state_blocks_what_it_should() {
        let kind = |state: &str, values: &[f64]| match judge(&row(state), values, true) {
            Verdict::Holds(_) => "holds",
            Verdict::FirstPass(_) => "first",
            Verdict::NotYet(_) => "not yet",
            Verdict::Broken(_) => "broken",
        };
        let (target, passing, miss) = ("state='target'", "state='passing'", "state='miss'\nerror=3");
        assert_eq!([kind(target, &[10.5]), kind(target, &[12.0]), kind(target, &[])], ["first", "not yet", "not yet"]);
        assert_eq!([kind(passing, &[10.5]), kind(passing, &[12.0]), kind(passing, &[])], ["holds", "broken", "broken"]);
        assert_eq!([kind(miss, &[10.5]), kind(miss, &[13.0]), kind(miss, &[13.1])], ["first", "holds", "broken"]);
        assert_eq!([kind(target, &[10.5, 10.6]), kind(passing, &[f64::NAN]), kind(miss, &[f64::NAN])], ["broken"; 3]);
        assert_eq!(kind(passing, &[10.0, 10.0]), "holds");
        let factor = "[[check]]\nid='A'\nquantity='q'\nexpected=10\nwithin_factor=2\nunit='m'\nsource='s'\nvenue='component test'\nstate='miss'\nerror=0.2";
        let factor = rows(factor).unwrap().remove(0);
        assert!(matches!(judge(&factor, &[2.0], true), Verdict::Holds(_)) && matches!(judge(&factor, &[1.9], true), Verdict::Broken(_)));
        assert!(matches!(judge(&row(passing), &[], false), Verdict::NotYet(_)));
    }
}
