//! One sitting with the whole game, without a window: the campaign, the place where the player is, its screen, the frame around it
//! and the guided steps. `helio-game` adds a window, a picture and sound. `stand/game` builds it.
//!
//! A test sits here as a player does: it gives inputs, lets time go by, and reads what is drawn.

use std::collections::BTreeMap;
use std::sync::Arc;

use helio_content::Content;
use helio_content::acts::Act;
use helio_driver::campaign::Campaign;
use helio_record::Place;
use helio_seen::Seen;
use helio_ui::camera::Pose;
use helio_ui::frame::Frame;
use helio_ui::screen::{Drawn, Input, Screen, Window};

use crate::steps::{Kept, Steps};

/// What a sitting is started with.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub window: Window,
    pub steps: Kept,
    /// How the key or the button of each action is called.
    pub keys: BTreeMap<String, String>,
    /// Writes the log of the sitting (docs/design/teaching/03, section 3.3), under this number. Only if asked to.
    pub log_as: Option<u32>,
}

pub struct Sitting {
    campaign: Campaign,
    content: Arc<Content>,
    options: Options,
    steps: Steps,
    frame: Frame,
    page: Option<Box<dyn Screen>>,
    /// The lines of the log, each of them JSON.
    lines: Vec<String>,
}

/// What the renderer needs for one picture.
#[derive(Clone, Debug)]
pub struct Picture {
    pub seen: Arc<Seen>,
    pub pose: Pose,
}

impl Sitting {
    /// Opens a campaign. Its first picture stands after the first `advance`.
    pub fn new(campaign: Campaign, content: Arc<Content>, options: Options) -> Sitting {
        let mut steps = Steps::new(options.steps.clone());
        steps.call_keys(options.keys.clone());
        Sitting { campaign, content, options, steps, frame: Frame::default(), page: None, lines: Vec::new() }
    }

    /// Something that the hand did.
    pub fn input(&mut self, input: Input) {
        let _ = input;
        unimplemented!("stand/game")
    }

    /// An act that has no place on a screen of its own, such as the first picture's "Step in", which is a key.
    pub fn act(&mut self, act: Act) {
        let _ = act;
        unimplemented!("stand/game")
    }

    /// So many real seconds go by, and everything is drawn anew.
    pub fn advance(&mut self, dt: f64) {
        let _ = dt;
        unimplemented!("stand/game")
    }

    /// Another device is used, or the player has put an action on another key.
    pub fn call_keys(&mut self, keys: BTreeMap<String, String>) {
        self.steps.call_keys(keys.clone());
        self.options.keys = keys;
    }

    /// The window has another size, or the player has changed what holds for everything that is shown.
    pub fn resize(&mut self, window: Window) {
        self.options.window = window;
    }

    pub fn place(&self) -> Option<&Place> {
        unimplemented!("stand/game")
    }

    /// The screen of the place, if it has one, and the frame over it.
    pub fn drawn(&self) -> impl Iterator<Item = &Drawn> {
        self.page.iter().map(|page| page.drawn()).chain([self.frame.drawn()])
    }

    pub fn picture(&self) -> Picture {
        unimplemented!("stand/game")
    }

    /// Throws away everything that can be made again from what the campaign gives. The next `advance` draws the same.
    pub fn forget_drawings(&mut self) {
        self.frame = Frame::default();
        self.page = None;
    }

    pub fn campaign(&self) -> &Campaign {
        &self.campaign
    }

    /// For a test that plants something, or moves the clock.
    pub fn campaign_mut(&mut self) -> &mut Campaign {
        &mut self.campaign
    }

    pub fn content(&self) -> &Content {
        &self.content
    }

    pub fn steps(&self) -> &Steps {
        &self.steps
    }

    /// The log of the sitting so far. Empty if nobody asked for one.
    pub fn log(&self) -> &[String] {
        &self.lines
    }
}
