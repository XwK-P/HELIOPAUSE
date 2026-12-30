//! What a page or a Console is given for one picture. `helio-driver` puts it together. The view alone isn't enough, because the
//! World knows neither how fast the clock runs nor what the player is drawing.

use alloc::sync::Arc;

use helio_record::{Names, Phrase, Place};
use helio_time::SimTime;

use crate::View;
use crate::bench::BenchView;
use crate::pages::Page;

/// The clock as the frame shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClockFace {
    pub now: SimTime,
    /// How many seconds of the campaign go by in one of the player's. 0 is a pause.
    pub rate: f64,
    /// What the player asked for. The clock can be slower.
    pub asked: f64,
    /// Why it is slower, or stands.
    pub because: Option<Phrase>,
    /// Run Ahead is on, and until when it will run if nothing happens.
    pub ahead: Option<SimTime>,
    /// Why Run Ahead can't be used now. Nothing if it can.
    pub no_run_ahead: Option<Phrase>,
}

#[derive(Clone, Debug, Default)]
pub struct Given {
    pub place: Place,
    pub view: Arc<View>,
    pub clock: ClockFace,
    /// As long as a draft is open.
    pub bench: Option<Arc<BenchView>>,
    /// The page of the Record that is open.
    pub page: Option<Arc<Page>>,
    /// What the numbers of names stand for, in the rows of a page and wherever a part is named.
    pub names: Arc<Names>,
}
