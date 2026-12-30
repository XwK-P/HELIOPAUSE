//! The shapes of the parts (CON-01 of docs/tech/06): what each machine makes of the list in `conformance/stand-console`.

use crate::flights::Job;
use crate::sheet::Answer;

pub const NAME: &str = "shapes";
pub use conformance_stand_console::prints::NOT_BUILT;

pub fn jobs() -> Vec<Job> {
    let ask = || Ok(conformance_stand_console::prints::answers().into_iter().map(|(shape, what, is)| Answer::new(NAME, &shape, what, is)).collect());
    vec![Box::new(ask)]
}
