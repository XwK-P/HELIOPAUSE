//! What a design is worth, worked out from its numbers and from what the agency knows (docs/tech/06, section 7.3). Pure functions:
//! the Bench, the core, the tests and `helio` call the same ones, so what is shown is what is charged. The truth is never an
//! argument.
#![no_std]
extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_belief::Known;
use helio_content::{Block, Chosen, Content, Draft, Site, Values};
use helio_record::{Counter, ObjectId, Value};
use helio_time::SimTime;
use helio_view::bench::{Bill, BillLine};
pub use helio_view::bench::{Design, Reason};
use helio_view::console::LineId;

/// A plan, a Site and the units that fire.
#[derive(Clone, Debug, PartialEq)]
pub struct Firing {
    /// A value for each `given` line, by its name.
    pub plan: BTreeMap<String, Value>,
    pub site: Arc<Site>,
    /// The fixed work of the Site on which it stands, such as `stand`.
    pub work: String,
    /// What each store holds, kg. A store that isn't named is full.
    pub stores: BTreeMap<String, f64>,
    /// By the names of the parts. A part without one counts as new.
    pub units: BTreeMap<String, Life>,
}

/// What a unit has behind it.
#[derive(Clone, Debug, PartialEq)]
pub struct Life {
    pub unit: ObjectId,
    /// It is on the stand already, so nobody has to mount it.
    pub mounted: bool,
    /// From 1, which is A, to 4.
    pub level: u8,
    /// Rated amounts: starts, seconds, fillings.
    pub used: Vec<(Counter, f64)>,
}

/// A value of a design: the part and the name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    pub part: String,
    pub name: String,
}

/// A value that moves a line of the sheet: how much of the limit one step more of it adds.
#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    pub value: Place,
    pub adds: f64,
}

/// Solves what the player holds, sizes what is `auto`, and puts each value on its step. A part that is another draft has to be put in
/// before, with [`Draft::filled`].
///
/// # Errors
/// Every reason why it can't.
pub fn settle(content: &Content, draft: &Draft) -> Result<Values, Vec<Reason>> {
    let _ = (content, draft);
    unimplemented!("stand/design")
}

/// Figures with their bands, the Margin Sheet and the hours, or the reasons when no engine closes. What needs a firing is absent
/// without one.
pub fn design(content: &Content, values: &Values, firing: Option<&Firing>, known: &Known) -> Design {
    let _ = (content, values, firing, known);
    unimplemented!("stand/design")
}

/// For a draft that doesn't close: the value nearest to what was typed here that does, sought from the default of this number. That is
/// for whoever doesn't know which value closed last. Nothing if the default doesn't close either, though another value might.
pub fn nearest(content: &Content, draft: &Draft, typed: &Place) -> Option<Chosen> {
    let _ = (content, draft, typed);
    unimplemented!("stand/design")
}

/// The same, sought between what was typed and the last value of this number that closed, in steps: in this sitting, or in the block
/// that the draft came from (docs/design/articles/03, section 3.7). The Bench asks here. Nothing if that one doesn't close either.
pub fn nearest_from(content: &Content, draft: &Draft, typed: &Place, closed: i64) -> Option<Chosen> {
    let _ = (content, draft, typed, closed);
    unimplemented!("stand/design")
}

/// The values that move this line, the strongest first.
pub fn movers(content: &Content, values: &Values, firing: Option<&Firing>, known: &Known, line: &LineId) -> Vec<Mover> {
    let _ = (content, values, firing, known, line);
    unimplemented!("stand/design")
}

/// The subsystems in which two blocks of a family differ, by their names in the schema. A sensor belongs to none.
pub fn differ(content: &Content, one: &Block, other: &Block) -> Vec<String> {
    let _ = (content, one, other);
    unimplemented!("stand/design")
}

/// Hours for the drawings and tools of a block, given those that were built already. 0 for one of them.
pub fn drawings(content: &Content, block: &Block, built: &[Block]) -> f64 {
    let _ = (content, block, built);
    unimplemented!("stand/design")
}

/// The whole bill of a firing, and of building one unit of the design, in hours and in days.
///
/// `design` has the hours that the parts need, under the names of the tables. The Site's own share, its crews and the shortest time
/// of each job come from `site`. `drawings` is what the function above says for a block that has none yet, and 0 for another one.
/// The jobs begin at `begins`, behind `waiting`, which is what the crew still has to do. From `repair` and `rebuild` of the Site
/// follows what it costs if the engine breaks.
pub fn bill(site: &Site, design: &Design, drawings: f64, begins: SimTime, waiting: &[BillLine]) -> Bill {
    let _ = (site, design, drawings, begins, waiting);
    unimplemented!("stand/design")
}
