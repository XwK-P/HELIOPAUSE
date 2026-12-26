//! The control room without its drawing: what the buttons do, what the gauges say, where the
//! cameras stand and how a benchmark is run and judged. The desktop game and the browser version
//! draw the same things from here.
//!
//! It reads instruments (`helio-view`) and never the true state (docs/tech/01, section 3).

pub mod benchmark;
pub mod camera;
pub mod captions;
pub mod frame_times;
pub mod gauges;
pub mod picture_size;
pub mod strip;
pub mod switch;
pub mod take;

/// For readouts: drawn for aircraft cockpits, with digits of equal width. License in `fonts/`.
pub const TEXT_FONT: &[u8] = include_bytes!("../fonts/B612-Regular.ttf");
/// For the title. License in `fonts/`.
pub const TITLE_FONT: &[u8] = include_bytes!("../fonts/Barlow-Light.ttf");
