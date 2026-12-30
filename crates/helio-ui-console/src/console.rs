//! The Console of the whole game (docs/design/procedures/05-the-console.md). It is generated from its article and the family
//! files, so it needs no line of code for an engine that somebody designs tomorrow.

use helio_content::Content;
use helio_shape::console::{ConsoleDef, ConsoleOf};
use helio_ui::screen::{Drawn, Input, Out, Screen, Window};
use helio_view::Given;
use helio_view::console::Article;

/// Of the stand or the vehicle that the place in [`Given`] names, with the panel at its foot. Where things stand comes from
/// `helio_shape::console`.
#[derive(Debug, Default)]
pub struct Console {
    drawn: Drawn,
    layout: ConsoleDef,
}

impl Console {
    /// Where everything stands, in cells.
    pub fn layout(&self) -> &ConsoleDef {
        &self.layout
    }
}

/// What the Console of an article is laid out from. The short names are measured in this language.
pub fn laid_out_from(article: &Article, content: &Content) -> ConsoleOf {
    let _ = (article, content);
    unimplemented!("stand/console")
}

impl Screen for Console {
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
