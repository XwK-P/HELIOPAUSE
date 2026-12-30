//! What stands around every place: the clock, the alerts, the way to the other places, the captions, and the line, the bracket and
//! the glossary of the guided steps (docs/direction/30, sections 3.3 and 4.1, and docs/design/teaching/02).

use std::collections::BTreeMap;

use helio_content::Content;
use helio_content::acts::Thing;
use helio_view::Given;

use crate::screen::{Drawn, Input, Out, Screen, Window};

/// It lies over the screen of the place.
#[derive(Debug, Default)]
pub struct Frame {
    drawn: Drawn,
    showing: Showing,
}

/// What the guided steps want to have shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Showing {
    /// The step that is due, by its id. The frame fills in its figures in braces from what it is given.
    pub step: Option<String>,
    pub above: Option<Above>,
    /// Neither the step nor its bracket is drawn, nor the sentence of a term that came up by itself. The control says "Show steps".
    pub hidden: bool,
    /// How the key or the button of an action is called now, on the device that was used last: `pause`, `step-in`, `step-out`.
    pub keys: BTreeMap<String, String>,
}

/// What stands in the upper row, over the step.
#[derive(Clone, Debug, PartialEq)]
pub enum Above {
    /// The sentence of a term that came up by itself, by its name.
    Term(String),
    /// The answer to Ask, until the next act and also while the steps are hidden: the sentence of a term, the `asked` of a step, or
    /// what a mark or a control is (docs/direction/30, section 3.4).
    Asked(Thing),
}

impl Frame {
    /// What stands there from the next `show` on. The bracket goes around the thing that the step names, where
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
