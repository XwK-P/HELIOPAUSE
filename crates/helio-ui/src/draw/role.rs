//! What a piece on a screen is there for (docs/direction/30, section 2). A screen gives each piece one of these roles, and whoever
//! reads the screen finds the piece by its role and by the thing it says something about.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Ground,
    /// A line that parts two regions, and the edge of a face.
    Edge,
    Heading,
    /// Of a thing, on its face or in its row.
    Name,
    /// A number with its unit, or the state of a switch.
    Figure,
    /// Prose, in the text face.
    Sentence,
    /// `EST`, `PLAN`, `SUSPECT`, `APPROXIMATE`, or a word such as "no reading".
    Tag,
    /// How old a reading is.
    Age,
    Scale,
    /// The live value on a dial, a tape or a bar.
    Needle,
    /// The planned value there.
    Planned,
    Band,
    /// The predicted trace over time.
    Predicted,
    /// The live trace over time.
    Live,
    /// Where a live trace left its band.
    Flag,
    /// A limit, by its kind.
    GateLimit,
    SheetLimit,
    /// The moment that a mark names on an axis of time.
    Moment,
    Call,
    /// What was measured, beside the Call.
    Outcome,
    /// The cover over a switch.
    Guard,
    /// Where a control stands.
    Lever,
    /// The hand has this control.
    Hand,
    /// Where the run wants a control that the hand has.
    Wanted,
    /// The stroke through a control that can't act.
    Barred,
    /// Not lit, or lit as a caution or a warning.
    Unlit,
    Caution,
    Warning,
    /// The state of a gate's row.
    Go,
    NoGo,
    /// A line of a drawing on the Bench.
    Drawn,
    /// The same of the design that it is compared with.
    Compared,
    /// A dimension of the drawing.
    Dimension,
    /// From an event on a Why trace to the one that led to it.
    Link,
    /// Three brackets that differ in shape and weight (section 2.6).
    Focus,
    Step,
    Running,
}

/// How a role is drawn. Lengths are in units of section 2.1: 1/720 of the height of the window, times the size of the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub role: Role,
    pub weight: f64,
    /// The length of a dash and of the gap behind it.
    pub dashes: Option<[f64; 2]>,
    pub hatched: bool,
    pub doubled: bool,
    pub filled: bool,
    /// What it is, such as `line`, `corners` or `circle`.
    pub form: &'static str,
}

/// Every style that a mark can have. No two of them are the same without their color (IFC-01).
pub fn styles() -> &'static [Style] {
    unimplemented!("stand/console")
}
