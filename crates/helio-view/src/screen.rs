//! What a page or a Console is given for one picture. `helio-driver` puts it together. The view alone isn't enough, because the
//! World knows neither how fast the clock runs nor what the player is drawing.

use alloc::sync::Arc;

use helio_record::{Names, Phrase, Place, RunId};
use helio_time::SimTime;

use crate::View;
use crate::bench::{BenchView, DraftLine};
use crate::console::Answer;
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

/// What the player has done while the clock stands. The core hears of it in the first step after the clock runs again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chosen {
    /// The answer at the gate of this run in this line. Until then it can be taken back.
    pub answer: Option<(RunId, u32, Answer)>,
    /// Every caution and warning that was lit at this time is acknowledged, and the sounder is silent for them already.
    pub acknowledged: Option<SimTime>,
}

#[derive(Clone, Debug, Default)]
pub struct Given {
    pub place: Place,
    pub view: Arc<View>,
    pub clock: ClockFace,
    pub chosen: Chosen,
    /// Every draft, in the order in which the player began them. `Edit::Open` and `Edit::Discard` name one by its place here.
    pub drafts: Arc<[DraftLine]>,
    /// As long as a draft is open.
    pub bench: Option<Arc<BenchView>>,
    /// The page of the Record that is open.
    pub page: Option<Arc<Page>>,
    /// What the numbers of names stand for, in the rows of a page and wherever a part is named.
    pub names: Arc<Names>,
}
