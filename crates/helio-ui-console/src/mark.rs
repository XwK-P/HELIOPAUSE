//! What a panel is made of. The shapes are `helio-ui`'s.

use helio_record::ChannelId;
use helio_ui::draw::{Color, Shape};

/// One thing drawn. A panel is a list of them, the lowest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// The channel it belongs to.
    pub of: Option<ChannelId>,
    pub kind: Kind,
    pub shape: Shape,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// The surface of the panel.
    Ground,
    /// The arc along the outer ends of the ticks.
    Dial,
    /// A division of a gauge's scale, and the number printed beside it.
    Tick {
        label: Option<String>,
    },
    /// The hatching of the predicted band, and the two sides of its edge that run around the pivot.
    Band,
    /// The two sides that point at the ends of the band.
    BandEdge,
    PlanPointer,
    Needle,
    /// Says that the value is past the end of the scale where it stands.
    PastEnd,
    /// The live value as a number.
    Figure,
    Text,
    /// The switch's frame.
    Plate,
    /// The part of a guard that is down which closes the switch in.
    Cover,
    Guard {
        up: bool,
    },
    Lever,
    Focus,
}
