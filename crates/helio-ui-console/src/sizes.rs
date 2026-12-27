//! How large things are on a panel of some height at some text size (docs/direction/30, sections 2.1, 2.5 and 8).

/// Nothing a flight depends on is smaller, in pixels.
const SMALLEST: f64 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    /// Capitals of a channel's name, of a unit, of a scale's numbers and other small labels, and of a figure, in pixels.
    pub name: f64,
    pub unit: f64,
    pub number: f64,
    pub figure: f64,
    /// A thin line.
    pub thin: f64,
    /// What a pixel at 1080 lines and the default text size has become. Neither fewer lines nor a smaller text size shrink it, so
    /// controls and gaps stay large enough for the smallest lettering.
    pub grown: f64,
}

impl Sizes {
    pub fn new(lines: f64, text: f64) -> Sizes {
        // A larger text size makes everything larger, also what a screen of few lines has at its smallest.
        let (screen, larger) = (lines / 1080.0, text.max(1.0));
        let capital = |default: f64| (default * screen * text).max(SMALLEST * larger);
        Sizes {
            name: capital(12.0),
            unit: capital(12.0),
            number: capital(9.0),
            figure: capital(18.0),
            thin: (lines / 720.0 * text).max(1.0),
            grown: screen.max(1.0) * larger,
        }
    }
}
