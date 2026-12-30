//! The Bench, where the player designs (docs/design/articles/02-the-bench.md). It draws what `helio-design` has worked out, and
//! calculates nothing itself. Every edit leaves it as a request.

use helio_content::Content;
use helio_ui::screen::{Drawn, Input, Out, Screen, Window};
use helio_view::Given;

/// The drawing, the values, the plan, the Margin Sheet, the Lines and the bill of the draft in [`Given`].
#[derive(Debug, Default)]
pub struct Bench {
    drawn: Drawn,
}

impl Screen for Bench {
    fn show(&mut self, given: &Given, content: &Content, window: Window) {
        let _ = (given, content, window);
        unimplemented!("stand/bench")
    }

    fn input(&mut self, input: Input) -> Vec<Out> {
        let _ = input;
        unimplemented!("stand/bench")
    }

    fn drawn(&self) -> &Drawn {
        &self.drawn
    }
}
