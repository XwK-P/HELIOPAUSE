//! What goes into the trial panel and comes out of it. It is told of its channels by address, so it needs no line of code for
//! each.

use helio_record::ChannelId;

/// A measured channel with its Line (docs/direction/30, section 2.1): the live value beside the predicted one and its band.
/// All in the unit of the channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub channel: ChannelId,
    /// Nothing while no reading comes in. The prediction doesn't depend on that.
    pub live: Option<f64>,
    pub plan: f64,
    /// The lower and the upper edge.
    pub band: [f64; 2],
}

/// A two-way channel and the position it was last ordered to. What the craft itself reports is a reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub channel: ChannelId,
    pub on: bool,
}

/// Everything a panel knows at one moment. The next one replaces it as a whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub readings: Vec<Reading>,
    pub switches: Vec<Position>,
}

/// A two-way channel and where the player wants it. This is all a panel may ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Throw {
    pub channel: ChannelId,
    pub to: bool,
}
