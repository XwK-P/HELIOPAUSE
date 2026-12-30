//! The pages of the Record: a test with its Why trace, Heritage, a unit and the open Inquiries (docs/design/record).

use helio_content::Content;
use helio_ui::screen::{Drawn, Input, Out, Screen, Window};
use helio_view::Given;

/// The page in [`Given`]. Every sentence on it stands in that page already, or comes from the text pack.
#[derive(Debug, Default)]
pub struct Record {
    drawn: Drawn,
}

impl Screen for Record {
    fn show(&mut self, given: &Given, content: &Content, window: Window) {
        let _ = (given, content, window);
        unimplemented!("stand/why-view")
    }

    fn input(&mut self, input: Input) -> Vec<Out> {
        let _ = input;
        unimplemented!("stand/why-view")
    }

    fn drawn(&self) -> &Drawn {
        &self.drawn
    }
}
