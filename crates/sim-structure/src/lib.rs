//! What tanks and shells bear: materials, the thickness of a wall, margins, life in fillings, and how deep the propellant stands
//! (docs/simulation/03-structures-and-mass.md).
#![no_std]

use helio_record::{Answer, NoAnswer, Question};

/// Any model of the document, by its id. docs/tech/10, section 4, lists what each takes and gives.
///
/// # Errors
/// The question names something that this crate doesn't know, or asks for what can't be.
pub fn ask(question: &Question) -> Result<Answer, NoAnswer> {
    let _ = question;
    unimplemented!("stand/structure")
}
