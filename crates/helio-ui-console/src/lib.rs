//! Consoles: needles and switches that act only through views and commands (docs/tech/06, section 2). A panel knows the last
//! view it was shown and nothing else of the simulation, and asks for a change only by the command it returns.
//!
//! [`Console`] is the whole game's. Everything else here is the trial panel of the groundwork.

mod console;
mod dial;
mod hatching;
mod layout;
mod lever;
mod mark;
mod panel;
mod scale;
mod shown;
mod sizes;

use helio_record::ChannelId;

pub use console::{Console, laid_out_from};
pub use dial::Scale;
pub use helio_ui::draw::{Color, Line, Point, Rect, Shape, Stroke};
pub use mark::{Kind, Mark};
pub use panel::{Control, Panel, Part};
pub use shown::{Position, Reading, Shown, Throw};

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
