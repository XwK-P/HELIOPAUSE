//! What stands around every place: the clock, the alerts, the way to the other places, the captions, and the line, the bracket and
//! the glossary of the guided steps (docs/direction/30, sections 3.3 and 4.1, and docs/design/teaching/02).

use helio_content::Content;
use helio_view::Given;

use crate::screen::{Drawn, Input, Out, Screen, Window};

/// It lies over the screen of the place.
#[derive(Debug, Default)]
pub struct Frame {
    drawn: Drawn,
    showing: Showing,
}

/// A guided step and a term, as `helio-game` has found that they are due.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Showing {
    /// By their names in the text pack.
    pub step: Option<String>,
    pub term: Option<String>,
}

impl Frame {
    /// Which step and which term stand there from the next `show` on. The bracket goes around the thing that the step names, where
    /// the screen below has drawn it.
    pub fn teach(&mut self, showing: Showing, below: &Drawn) {
        let _ = below;
        self.showing = showing;
    }
}

impl Screen for Frame {
    fn show(&mut self, given: &Given, content: &Content, window: Window) {
        let _ = (given, content, window);
        unimplemented!("stand/console")
    }

    fn input(&mut self, input: Input) -> Vec<Out> {
        let _ = input;
        unimplemented!("stand/console")
    }

    fn drawn(&self) -> &Drawn {
        &self.drawn
    }
}
