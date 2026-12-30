//! What things are made of.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// An entry of the material library, such as `nickel-alloy`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Material {
    pub id: String,
    /// kg/m³.
    pub density: f64,
    /// By the names of docs/simulation/03, such as `yield-strength`: temperature in K, going up, and the value in SI units.
    pub properties: BTreeMap<String, Vec<(f64, f64)>>,
    /// What the renderer draws it with, by the names of docs/tech/06, section 3.
    pub look: BTreeMap<String, f64>,
}
