//! What somebody has in the hand, and what follows for the run (docs/design/procedures/04, section 4.3). The core keeps one of these
//! beside each run.

use alloc::vec::Vec;

use helio_command::Refusal;
use helio_record::{ChannelId, Value};

use crate::{Channels, Run};

helio_math::state! {
    /// The controls of a vehicle or a stand that are in the hand, as long as one test lasts.
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Hands {
        /// In the order in which they were taken.
        saved held: Vec<ChannelId>,
        /// What the ending has set. No hand can have these until it is over.
        saved ending: Vec<ChannelId>,
        saved flown: bool,
    }
}

impl Hands {
    /// An order by hand. A switch or a setting is in the hand from now on, also if it stands there already. A verb takes nothing.
    /// `stands` is where the control stands now, and nothing for a verb.
    ///
    /// Gives whether the order is an event 32 `by-hand`: it is one if it moves the control or takes it.
    ///
    /// # Errors
    /// There is no such control, it doesn't go there, or the ending has it.
    pub fn order(&mut self, channel: &ChannelId, to: Option<&Value>, stands: Option<&Value>, on: &dyn Channels) -> Result<bool, Refusal> {
        let _ = (channel, to, stands, on);
        unimplemented!("stand/procedures")
    }

    /// Whether an order of a run reaches its control. While that is in the hand it doesn't, and is logged as dropped. A verb always
    /// gets through. So does the ending, which takes the control out of the hand.
    pub fn lets_through(&mut self, channel: &ChannelId, ending: bool, on: &dyn Channels) -> bool {
        let _ = (channel, ending, on);
        unimplemented!("stand/procedures")
    }

    /// Gives a control back. It goes to where the run last wanted it, also if that order was dropped. Nothing if it stays where it
    /// is.
    pub fn give_back(&mut self, channel: &ChannelId, run: Option<&Run>) -> Option<Value> {
        let _ = (channel, run);
        unimplemented!("stand/procedures")
    }

    /// The ending is over, and the hand may have again what it had set.
    pub fn ending_over(&mut self) {
        self.ending.clear();
    }

    /// The test has ended. Every hold ends with it, and the controls stay where they are.
    pub fn test_over(&mut self) {
        *self = Hands::default();
    }

    /// What is in the hand, in the order in which it was taken.
    pub fn held(&self) -> &[ChannelId] {
        &self.held
    }

    pub fn holds(&self, channel: &ChannelId) -> bool {
        self.held.contains(channel)
    }

    /// Somebody has moved or taken a control in this test: "flown by hand" in the row of the test.
    pub fn flown(&self) -> bool {
        self.flown
    }
}
