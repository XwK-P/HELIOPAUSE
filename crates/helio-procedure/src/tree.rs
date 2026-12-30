//! The tree of a text (docs/tech/05, section 5). Both views edit it, and each has every line once and in the same order.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use helio_units::{Address, Expression, Wrong};

/// A whole text.
#[derive(Clone, Debug, PartialEq)]
pub struct Procedure {
    pub name: String,
    /// Such as `base.static-fire`, or `own.static-fire`.
    pub id: String,
    pub language: u32,
    pub made_for: For,
    pub runs_on: RunsOn,
    pub declarations: Vec<Line<Declaration>>,
    pub steps: Vec<Line<Step>>,
}

/// With the comment that stands over it or behind it, without its `#`.
#[derive(Clone, Debug, PartialEq)]
pub struct Line<T> {
    pub comments: Vec<String>,
    pub says: T,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum For {
    Vehicle(String),
    Site(String),
    Route(String),
    Agency,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunsOn {
    Board,
    Ground,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Declaration {
    /// A value that the plan can change. `kind` is a dimension, or `date`, `number`, `count` or `bool`.
    Given {
        name: String,
        kind: String,
        default: Expression,
    },
    Limit {
        holds: Expression,
        otherwise: String,
    },
    Aim(Aim),
    OnAbort(Vec<Line<Step>>),
}

/// Where a flight is to go. Its values have names, such as `periapsis`.
#[derive(Clone, Debug, PartialEq)]
pub struct Aim {
    pub name: String,
    /// `flyby`, `orbit`, `place` or `meeting`.
    pub kind: String,
    pub at: String,
    pub with: Vec<(String, Expression)>,
}

/// How long something may take.
#[derive(Clone, Debug, PartialEq)]
pub enum Bound {
    Forever,
    /// After this, the test is stopped with these words.
    OrAbort(Expression, String),
    OrGoOn(Expression),
}

/// One way through an `if`.
#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub when: Expression,
    pub steps: Vec<Line<Step>>,
}

/// How a burn points.
#[derive(Clone, Debug, PartialEq)]
pub enum Steer {
    /// Along the path, across it and to its side.
    By(Box<[Expression; 3]>),
    /// Toward an aim. Nothing for `?`.
    Toward(Option<String>, Expression),
}

/// A statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Step(String, Vec<Line<Step>>),
    Set(Address, Expression),
    Var(String, Expression),
    Let(String, Expression),
    Do(Address),
    Wait(Expression),
    WaitUntil(Expression, Bound),
    Hold {
        channel: Address,
        at: Expression,
        until: Expression,
        bound: Bound,
    },
    Gate {
        title: String,
        answers: GateAnswers,
        /// The quantities that the Call offers, one or two.
        calls: Vec<String>,
        needs: Expression,
        within: Expression,
        otherwise: Vec<Line<Step>>,
    },
    Burn {
        title: String,
        with: Address,
        at: Expression,
        steer: Steer,
        bound: Bound,
    },
    If(Vec<Branch>, Option<Vec<Line<Step>>>),
    When(Expression, Vec<Line<Step>>),
    Whenever(Expression, Vec<Line<Step>>),
    Together(Vec<Vec<Line<Step>>>),
    Quiet(String),
    /// `?`: something is missing here.
    Gap,
    RepeatTimes(u32, Vec<Line<Step>>),
    RepeatEvery(Expression, Vec<Line<Step>>),
    /// Another Procedure by its id. Nothing for `?`.
    Start(Option<String>),
    Stop(String),
    Abort(String),
    AlertFlight(String),
    Note(String),
}

/// Who answers a gate that has run out of time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GateAnswers {
    #[default]
    Player,
    Auto,
    Hold,
}

/// Reads the code view, a text of a `.procedure` file.
///
/// # Errors
/// Every place at which it isn't one, the first first.
pub fn read(text: &str) -> Result<Procedure, Vec<Wrong>> {
    let _ = text;
    unimplemented!("stand/procedures")
}

/// The one way to write a text. Reading that gives the same tree.
pub fn written(procedure: &Procedure) -> String {
    let _ = procedure;
    unimplemented!("stand/procedures")
}
