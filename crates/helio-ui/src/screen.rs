//! One form for everything that fills the window: a Console, the Bench, a page of the Record, the frame around them. It is told
//! what there is to show, takes what the hand does, and says what it has drawn and where. It never asks the simulation anything.
//!
//! A test works a screen as a player does, and reads it as one: `drawn` has every word with its place.

use helio_command::Request;
use helio_content::Content;
use helio_content::acts::{Act, Thing};
use helio_content::bracket;
use helio_shape::console::Wording;
use helio_view::Given;

use crate::draw::{Color, Point, Rect, Role, Shape};

/// What it is drawn for: the window, and what the player has set for everything that is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    /// Width and height in points. Everything a screen says of places is in points from the upper left corner.
    pub size: [f64; 2],
    /// Of the text: 1 is the default, and three quarters to 2 are offered.
    pub text: f64,
    pub high_contrast: bool,
    /// Dark ink on a light ground.
    pub light: bool,
    /// What is said on the loop stands in the frame.
    pub captions: bool,
    /// "Wording at first": for every instrument and every trace whose wording nobody has chosen yet.
    pub wording: Wording,
}

impl Window {
    /// Of this size, with everything else as it is for a new player.
    pub fn new(size: [f64; 2]) -> Window {
        Window { size, text: 1.0, high_contrast: false, light: false, captions: true, wording: Wording::Plain }
    }
}

/// What the hand does.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    PointerAt(Point),
    /// The first button of the pointer, where it is.
    Press,
    Release,
    /// Lines, down is above zero.
    Scroll(f64),
    /// To the next control, or the one before it.
    Next,
    Before,
    /// "Point and act" without a pointer: uses the control that has the focus, as a click would. A guard goes up, and the switch under
    /// it is a control of its own, so a Commit takes a move of the focus between two of these. It is not "Accept", which takes what
    /// the caption line offers and never Commits (docs/direction/30-interface.md, section 8).
    Use,
    /// Moves a value by so many steps.
    Turn(i32),
    /// Out of what is open, one step.
    Back,
    /// "Ask": what is this?
    Ask,
    Type(String),
    /// A key with a letter or a number that a screen gives a meaning to, such as `S` for "Stop the test".
    Key(char),
}

/// What comes of an input.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// For the program that runs the core.
    Request(Request),
    /// Something that the core never hears of, and that the guided steps wait for.
    Act(Act),
}

/// Everything that a screen shows now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    /// The lowest first.
    pub pieces: Vec<Piece>,
    /// Whatever answers to the hand, in the order in which the focus goes through it.
    pub controls: Vec<Control>,
    /// Where the thing of each name stands that a step can put its bracket around. A name that isn't in view is missing.
    pub brackets: Vec<(bracket::Mark, Rect)>,
}

/// One thing drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// What it is there for. A test finds a piece by it.
    pub role: Role,
    /// What it says something about.
    pub of: Option<Thing>,
    pub shape: Shape,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    /// What it does, such as `gate.switch`, `start.guard` or `plan.duration`. No two on a screen have the same.
    pub id: String,
    pub of: Option<Thing>,
    pub place: Rect,
    /// For a guard, whether it is up.
    pub up: Option<bool>,
    /// Why it can't act now, as the screen says it.
    pub refused: Option<String>,
}

pub trait Screen {
    /// Takes in what there is to show now. The same input gives the same picture, whatever was shown before.
    fn show(&mut self, given: &Given, content: &Content, window: Window);

    /// Something that the hand did, and what comes of it. A screen that has changed by it draws itself anew.
    fn input(&mut self, input: Input) -> Vec<Out>;

    fn drawn(&self) -> &Drawn;
}

impl Drawn {
    /// Every word in view, in the order in which it is drawn.
    pub fn words(&self) -> impl Iterator<Item = (&str, Rect)> {
        self.pieces.iter().filter_map(|piece| match &piece.shape {
            Shape::Text(line) => Some((line.words.as_str(), line.place)),
            _ => None,
        })
    }

    pub fn control(&self, id: &str) -> Option<&Control> {
        self.controls.iter().find(|control| control.id == id)
    }

    pub fn bracket(&self, mark: &bracket::Mark) -> Option<Rect> {
        self.brackets.iter().find(|(known, _)| known == mark).map(|(_, place)| *place)
    }
}
