//! One craft's steps ahead of the clock. They can be worked out from the World again, so emptying them changes no result.

use alloc::collections::VecDeque;

use helio_ephemeris::Ephemeris;
use helio_frames::BodyId;
use helio_time::SimTime;
use helio_world::campaign::Craft;
use sim_orbit::{Coast, Event, EventKind, Leg, NoLeg};

#[derive(Clone, Debug, Default)]
pub struct Ahead {
    /// The first starts at the craft's anchor in the World, and each other one where the one before it ends.
    legs: VecDeque<Leg>,
    /// Why there are no more after these, and from when on.
    end: Option<(NoLeg, SimTime)>,
}

impl Ahead {
    /// Adds steps until they reach past a time, or there are no more.
    pub fn extend(&mut self, craft: &Craft, sky: &Ephemeris, horizon: SimTime, work: &mut u64) {
        while self.end.is_none() {
            let from: &Coast = match self.legs.back() {
                None => &craft.coast,
                Some(leg) => match &leg.after {
                    Some(after) if leg.until < horizon => after,
                    _ => return,
                },
            };
            match craft.flight(sky).leg(from, work) {
                Ok(leg) => self.legs.push_back(leg),
                Err(why) => self.end = Some((why, from.at)),
            }
        }
    }

    /// How far events have been searched for. `None` if nothing can come after what has been found.
    pub fn searched(&self) -> Option<SimTime> {
        match self.end {
            Some((NoLeg::EndOfSky, _)) => None,
            Some((NoLeg::Fault, at)) => Some(at),
            None => self.legs.back().filter(|leg| leg.after.is_some()).map(|leg| leg.until),
        }
    }

    /// From when on the craft's numbers aren't finite.
    pub fn fault(&self) -> Option<SimTime> {
        self.end.filter(|(why, _)| *why == NoLeg::Fault).map(|(_, at)| at)
    }

    /// Pretends that the step after these fails, and says when it would start.
    #[cfg(test)]
    pub fn fail_after_these(&mut self) -> SimTime {
        let at = self.legs.back().expect("there are steps").until;
        self.end = Some((NoLeg::Fault, at));
        at
    }

    pub fn impact(&self) -> Option<SimTime> {
        let last = self.legs.back()?.events.last()?;
        (last.kind == EventKind::Impact).then_some(last.at)
    }

    /// Moves the craft's anchor to the start of the step that spans `next`, and tells the events after `clock` up to then.
    /// Returns whether the craft still exists.
    pub fn commit(&mut self, craft: &mut Craft, clock: SimTime, next: SimTime, mut tell: impl FnMut(Event)) -> bool {
        while let Some(leg) = self.legs.front() {
            leg.events.iter().filter(|event| clock < event.at && event.at <= next).for_each(|event| tell(*event));
            if leg.until > next {
                break;
            }
            let passed = self.legs.pop_front().and_then(|leg| leg.after);
            let Some(after) = passed else { return false };
            craft.coast = after;
        }
        true
    }

    /// Keeps the craft's numbers about a body from now on, or gives the choice back. The path so far stands, and the state now
    /// comes from one shorter step from the anchor.
    pub fn hold(&mut self, craft: &mut Craft, origin: Option<BodyId>, sky: &Ephemeris, clock: SimTime, work: &mut u64) {
        let anchor = craft.coast.at;
        self.extend(craft, sky, clock, work);
        if let Some(leg) = self.legs.front() {
            craft.coast = craft.flight(sky).cut(&craft.coast, leg, clock, work);
        }
        craft.held = origin;
        craft.coast = craft.flight(sky).settle(craft.coast.clone(), anchor);
        *self = Ahead::default();
    }
}
