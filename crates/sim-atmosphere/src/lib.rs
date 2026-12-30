//! The air at a place: pressure, density, temperature and wind
//! (docs/simulation/04-aerodynamics-atmospheres-entry.md).
#![no_std]

use helio_record::{Answer, NoAnswer, Question};

/// Any model of the document, by its id. docs/tech/10, section 4, lists what each takes and gives.
///
/// # Errors
/// The question names something that this crate doesn't know, or asks for what can't be.
pub fn ask(question: &Question) -> Result<Answer, NoAnswer> {
    let _ = question;
    unimplemented!("stand/air")
}
