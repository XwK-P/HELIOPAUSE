//! What the tests of the Stand's physics share. They know the game's code only through the four functions `ask` of
//! docs/tech/10, section 4. README.md says what a builder has to know to pass.

pub mod contour;
pub mod engines;
pub mod random;
pub mod table;
pub mod trace;

use std::panic::{AssertUnwindSafe, catch_unwind};

use helio_record::{Answer, NoAnswer, Question};
pub use trace::Trace;

/// Outside pressure at sea level, Pa.
pub const SEA_LEVEL: f64 = 101_325.0;
/// Standard gravity, m/s².
pub const G0: f64 = 9.806_65;
pub const BAR: f64 = 1e5;

/// Starts a question to a model of the documents. What it doesn't name is the first engine's, or the supplied tank's.
pub fn question(model: &str) -> Question {
    Question::of(model)
}

/// What a model answered, or that it didn't.
pub struct Reply {
    model: String,
    answer: Result<Answer, String>,
}

/// Puts a question to the crate that has the model. A model that isn't there yet, or that refuses, answers everything
/// with what is not a number, so one gap doesn't hide what the rest of a test measures.
pub fn ask(question: &Question) -> Reply {
    let door = match question.model.split('-').next() {
        Some("STR") => sim_structure::ask,
        Some("AER") => sim_atmosphere::ask,
        Some("FLR") => sim_failure::ask,
        _ => sim_propulsion::ask,
    };
    let answer = match catch_unwind(AssertUnwindSafe(|| door(question))) {
        Ok(Ok(answer)) => Ok(answer),
        Ok(Err(refused)) => Err(spell(&refused)),
        Err(_) => Err("panicked".into()),
    };
    if let Err(why) = &answer {
        println!("{} {}: {why}", question.model, given(question));
    }
    Reply { model: question.model.clone(), answer }
}

fn given(question: &Question) -> String {
    question.given.iter().map(|(name, value)| format!("{name}={value:?} ")).collect()
}

fn spell(refused: &NoAnswer) -> String {
    match refused {
        NoAnswer::UnknownModel => "unknown model".into(),
        NoAnswer::UnknownName(name) => format!("unknown name {name}"),
        NoAnswer::Missing(name) => format!("missing {name}"),
        NoAnswer::OutOfRange(name) => format!("out of range {name}"),
        NoAnswer::Impossible(why) => format!("impossible {why}"),
    }
}

impl Reply {
    /// Whether the model gave no answer at all, for tests that draw cases until enough of them have one.
    pub fn refused(&self) -> bool {
        self.answer.is_err()
    }

    /// A number by its name, or what is not a number.
    pub fn number(&self, name: &str) -> f64 {
        let found = self.answer.as_ref().ok().and_then(|answer| answer.number(name));
        if found.is_none() && self.answer.is_ok() {
            println!("{} gives no number {name}", self.model);
        }
        found.unwrap_or(f64::NAN)
    }

    /// 1 if the name that the model gives is this one and 0 if it is another. What is not a number if it gives none.
    pub fn says(&self, name: &str, word: &str) -> f64 {
        let found = self.answer.as_ref().ok().and_then(|answer| answer.name(name));
        if found.is_none() && self.answer.is_ok() {
            println!("{} gives no name {name}", self.model);
        }
        found.map_or(f64::NAN, |said| f64::from(u8::from(said == word)))
    }

    /// What changes with time, or an empty trace, in which everything is not a number.
    pub fn trace(&self, name: &str) -> Trace {
        let found = self.answer.as_ref().ok().and_then(|answer| answer.trace(name));
        if found.is_none() && self.answer.is_ok() {
            println!("{} gives no trace {name}", self.model);
        }
        // not a limit: every reading of an empty trace is not a number
        Trace(found.map(<[_]>::to_vec).unwrap_or_default())
    }

    /// Every number of the answer by its name, for tests that compare two whole answers.
    pub fn numbers(&self) -> Vec<(String, f64)> {
        let Ok(answer) = &self.answer else { return Vec::new() };
        answer.values.iter().filter_map(|(name, value)| Some((name.clone(), value.number()?))).collect()
    }
}

/// How far a value is from what it should be, as a share of that and without a sign.
pub fn off(value: f64, wanted: f64) -> f64 {
    (value / wanted - 1.0).abs()
}
