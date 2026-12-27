//! Consoles: needles and switches that act only through views and commands (docs/tech/06, section 2). A panel knows the last
//! view it was shown and nothing else of the simulation, and asks for a change only by the command it returns.

mod dial;
mod geometry;
mod hatching;
mod layout;
mod lettering;
mod lever;
mod mark;
mod panel;
mod scale;
mod sizes;

use helio_command::ChannelId;

pub use dial::Scale;
pub use geometry::{Point, Rect};
pub use lettering::Line;
pub use mark::{Color, Kind, Mark, Shape, Stroke};
pub use panel::{Control, Panel, Part};

/// One channel of a craft or a Site, as a panel is built from it.
#[derive(Clone, Debug)]
pub struct Channel {
    pub address: ChannelId,
    pub name: String,
    pub instrument: Instrument,
}

/// What shows a channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instrument {
    Gauge(Scale),
    Switch { is_guarded: bool },
}
