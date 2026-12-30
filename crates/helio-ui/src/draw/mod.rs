//! What every instrument and page is drawn with. A page is a list of shapes, the lowest first, and whoever has a graphics card
//! draws them.

mod geometry;
mod lettering;
mod role;
mod shape;

pub use geometry::{Point, Rect, toward};
pub use lettering::{Face, Line, narrowest, wrapped};
pub use role::{Role, Style, styles};
pub use shape::{Color, Shape, Stroke};
