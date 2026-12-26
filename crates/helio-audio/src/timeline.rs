//! What the stand has been sending out, keyed on the moment it was sent.
//!
//! A listener reads this history at `now - distance / speed of sound`. That is why the roar
//! reaches a camera at 1,000 m three seconds late and stops three seconds late.

use crate::cue::{Cue, numbers, phase};
use crate::dsp::{Noise, TICK, reach, smoothstep};

/// Ticks between two entries of the history.
const STRIDE: u64 = 4;
const ENTRIES: usize = 8_192;
const EVENTS: usize = 128;
const PENDING: usize = 8;

numbers! {
    /// Everything the stand radiates at one moment.
    Emission, EMISSION_VALUES {
        /// Sound power of the jet, W.
        power,
        speed,
        /// The speed that sets the roar's pitch, m/s.
        pitch,
        diameter,
        separated,
        outflow,
        /// Force of the jet, N.
        thrust,
        chamber,
        shaft,
        igniter,
        chill,
        lazy,
        steam,
        /// 0 to 1, how unevenly the engine burns while starting and stopping.
        rough,
        deluge,
        /// 0 to 1, water flashing to steam on hot steel.
        boil,
        vent,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EventKind {
    /// A pneumatic valve hitting its stop.
    #[default]
    Valve,
    IgniterPop,
    /// The chamber lights: soft, or a bang when unburned propellant had gathered.
    LightUp,
    /// A pocket of unburned propellant going off in the open.
    Pop,
    /// Metal shrinking under frost, or cooling after a run.
    Tick,
}

impl EventKind {
    /// Too weak to be heard beyond the stand's surroundings.
    pub fn is_small(self) -> bool {
        matches!(self, EventKind::Valve | EventKind::IgniterPop | EventKind::Tick)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Event {
    pub tick: u64,
    pub kind: EventKind,
    /// 0 to 1.
    pub strength: f32,
}

/// The stand's own slow states, which nobody else simulates.
struct Stand {
    chance: Noise,
    phase: f32,
    igniter_lit: bool,
    burning: bool,
    heat: f32,
    /// Seconds since the engine last burned.
    since_fire: f32,
}

impl Default for Stand {
    fn default() -> Self {
        Stand { chance: Noise::new(77), phase: phase::OFF, igniter_lit: false, burning: false, heat: 0.0, since_fire: 1.0e3 }
    }
}

impl Stand {
    /// A stand that has been as `cue` says for a while. Nothing on it has just happened.
    fn joined(cue: &Cue) -> Self {
        let burning = cue.chamber > GONE_OUT;
        Stand { phase: cue.phase, igniter_lit: cue.igniter > IGNITER_LIT, burning, heat: warmth(cue.chamber), ..Stand::default() }
    }
}

/// The igniter counts as lit above this. This and the next two are Tuned by judgment.
const IGNITER_LIT: f32 = 0.2;
/// Chamber pressure over rated at which the engine lights, and at which it has gone out.
const LIT: f32 = 0.03;
const GONE_OUT: f32 = 0.01;
/// Strength of a light-up. Every start is a soft one until `Seen` tells how much unburned propellant
/// had gathered. Tuned by judgment.
const SOFT_LIGHT_UP: f32 = 0.22;
/// How often a pocket of leftover alcohol pops, per kilogram, and the most per second. All of it
/// is 0.45 kg, so about six pops are heard after a run. Tuned by judgment.
const POPS_PER_KG: f32 = 13.0;
const MOST_POPS: f32 = 10.0;
/// Time that the steel takes to heat and to cool, s. Tuned by judgment.
const HEATING: f32 = 2.5;
const COOLING: f32 = 11.0;
/// Ticks per second of cooling and of frosted metal. Tuned by judgment.
const COOLING_TICKS: f32 = 3.2;
const FROST_TICKS: f32 = 0.5;

/// How hot this chamber pressure makes the steel in the end, 0 to 1.
fn warmth(chamber: f32) -> f32 {
    smoothstep(0.1, 0.6, chamber)
}

pub struct Timeline {
    history: Box<[Emission]>,
    events: [Event; EVENTS],
    event_count: u64,
    pending: [Cue; PENDING],
    pending_count: usize,
    from: Cue,
    to: Cue,
    /// Seconds into the current frame, and its length.
    elapsed: f32,
    length: f32,
    pub now: Cue,
    pub tick: u64,
    scene: f32,
    stand: Stand,
    tick_seconds: f32,
    rate: f32,
}

impl Timeline {
    pub fn new(rate: f32) -> Self {
        Timeline::empty(vec![Emission::default(); ENTRIES].into_boxed_slice(), rate)
    }

    fn empty(history: Box<[Emission]>, rate: f32) -> Self {
        Timeline {
            history,
            events: [Event::default(); EVENTS],
            event_count: 0,
            pending: [Cue::default(); PENDING],
            pending_count: 0,
            from: Cue::default(),
            to: Cue::default(),
            elapsed: 0.0,
            length: 0.0,
            now: Cue::default(),
            tick: 0,
            scene: 0.0,
            stand: Stand::default(),
            tick_seconds: TICK as f32 / rate,
            rate,
        }
    }

    pub fn push(&mut self, cue: Cue) {
        if self.pending_count == PENDING {
            self.pending.copy_within(1.., 0);
            self.pending_count -= 1;
        }
        self.pending[self.pending_count] = cue;
        self.pending_count += 1;
    }

    /// A frame has been played.
    pub fn has_begun(&self) -> bool {
        self.length > 0.0
    }

    /// A frame of another scene waits. It is played only after `start_over`.
    pub fn is_over(&self) -> bool {
        self.pending[..self.pending_count].last().is_some_and(|cue| cue.scene != self.scene)
    }

    /// Forgets everything but the frames of the scene that waits. Allocates nothing.
    pub fn start_over(&mut self) {
        let old = std::mem::replace(self, Timeline::empty(Box::default(), self.rate));
        self.history = old.history;
        let waiting = &old.pending[..old.pending_count];
        let scene = waiting.last().map_or(old.scene, |cue| cue.scene);
        waiting.iter().filter(|cue| cue.scene == scene).for_each(|cue| self.push(*cue));
        self.scene = scene;
    }

    /// The first frame says how the stand has been all along, so nothing starts with it.
    fn begin(&mut self, cue: Cue) {
        (self.to, self.now) = (cue, cue);
        self.stand = Stand::joined(&cue);
        self.history.fill(self.emission());
    }

    /// Moves one tick on. Returns true when the listener has just been put somewhere else.
    pub fn advance(&mut self) -> bool {
        self.tick += 1;
        self.elapsed += self.tick_seconds;
        let mut cut = false;
        if self.elapsed >= self.length && self.pending_count > 0 && self.pending[0].scene == self.scene {
            if !self.has_begun() {
                self.begin(self.pending[0]);
            }
            self.from = self.to;
            self.to = self.pending[0];
            self.pending.copy_within(1.., 0);
            self.pending_count -= 1;
            let late = self.elapsed - self.length;
            self.elapsed = if late < self.tick_seconds { late } else { 0.0 };
            // Catch up gently when frames have piled up behind a stalled callback.
            self.length = self.to.dt / (1.0 + 0.5 * self.pending_count as f32);
            keep_jet(&mut self.from, &mut self.to);
            self.move_valves(self.to.phase);
            cut = is_cut(&self.from, &self.to);
            if cut {
                self.from = self.from.seen_from(&self.to);
            }
        }
        let t = if self.length > 0.0 { (self.elapsed / self.length).min(1.0) } else { 1.0 };
        self.now = self.from.blend(&self.to, t);
        let (heat, goal) = (self.stand.heat, warmth(self.now.chamber));
        self.stand.heat += (goal - heat) * reach(if goal > heat { HEATING } else { COOLING }, self.rate);
        if self.tick.is_multiple_of(STRIDE) {
            self.history[(self.tick / STRIDE) as usize % ENTRIES] = self.emission();
        }
        let now = self.now;
        self.light_and_stop(&now);
        self.pop_and_tick(&now);
        cut
    }

    fn emission(&self) -> Emission {
        let (now, stand) = (self.now, &self.stand);
        let changing = stand.phase != phase::MAINSTAGE;
        let unsteady = smoothstep(0.005, 0.1, now.chamber) * (1.0 - smoothstep(0.6, 0.92, now.chamber));
        Emission {
            power: now.power,
            speed: now.speed,
            pitch: now.pitch,
            diameter: now.diameter,
            separated: now.separated,
            outflow: now.outflow,
            thrust: now.thrust,
            chamber: now.chamber,
            shaft: now.shaft,
            igniter: now.igniter,
            chill: now.chill,
            lazy: now.lazy,
            steam: now.steam,
            rough: if changing { unsteady } else { 0.0 },
            deluge: now.deluge,
            boil: stand.heat * smoothstep(0.0, 80.0, now.deluge),
            vent: now.vent,
        }
    }

    fn move_valves(&mut self, next: f32) {
        if next == self.stand.phase {
            return;
        }
        let clacks = match next {
            phase::OFF | phase::READY => 0,
            phase::CHILLDOWN | phase::SPOOL => 1,
            phase::SHUTDOWN => 3,
            _ => 2,
        };
        self.stand.phase = next;
        for clack in 0..clacks {
            let strength = self.stand.chance.between(0.4, 1.0);
            let wait = clack as f32 * self.stand.chance.between(0.05, 0.11);
            self.record_later(EventKind::Valve, strength, wait);
        }
    }

    fn light_and_stop(&mut self, now: &Cue) {
        let dt = self.tick_seconds;
        if now.igniter > IGNITER_LIT && !self.stand.igniter_lit {
            self.stand.igniter_lit = true;
            self.record(EventKind::IgniterPop, 1.0);
        } else if now.igniter < 0.05 {
            self.stand.igniter_lit = false;
        }
        let stand = &mut self.stand;
        stand.since_fire += dt;
        if now.chamber > LIT && !stand.burning && stand.phase != phase::SHUTDOWN {
            stand.burning = true;
            self.record(EventKind::LightUp, SOFT_LIGHT_UP);
        } else if now.chamber < GONE_OUT && stand.burning {
            stand.burning = false;
            stand.since_fire = 0.0;
        }
    }

    fn pop_and_tick(&mut self, now: &Cue) {
        let dt = self.tick_seconds;
        let stand = &mut self.stand;
        if stand.chance.unit() < (POPS_PER_KG * now.lazy).min(MOST_POPS) * dt {
            // The flame left over after a run flutters more than it bangs.
            let strength = stand.chance.between(0.03, 0.18);
            self.record(EventKind::Pop, strength);
        }
        let stand = &mut self.stand;
        let cooling = if !stand.burning && stand.since_fire > 1.2 { COOLING_TICKS * stand.heat } else { 0.0 };
        let frost = if stand.burning { 0.0 } else { FROST_TICKS * (now.chill + 4.0 * now.vent).min(1.0) };
        if stand.chance.unit() < (cooling + frost) * dt {
            let strength = stand.chance.between(0.15, if cooling > 0.1 { 1.0 } else { 0.4 });
            self.record(EventKind::Tick, strength);
        }
    }

    fn record(&mut self, kind: EventKind, strength: f32) {
        self.record_later(kind, strength, 0.0);
    }

    /// Events stay in the order in which they happen. One that is still to come moves back a place.
    fn record_later(&mut self, kind: EventKind, strength: f32, seconds: f32) {
        let event = Event { tick: self.tick + (seconds / self.tick_seconds) as u64, kind, strength };
        let oldest = self.event_count.saturating_sub(EVENTS as u64 - 1);
        let mut place = self.event_count;
        while place > oldest && self.events[(place - 1) as usize % EVENTS].tick > event.tick {
            self.events[place as usize % EVENTS] = self.events[(place - 1) as usize % EVENTS];
            place -= 1;
        }
        self.events[place as usize % EVENTS] = event;
        self.event_count += 1;
    }

    /// What the stand was sending `delay` seconds ago.
    pub fn read(&self, delay: f32) -> Emission {
        let newest = self.tick / STRIDE;
        let age = f64::from(delay.max(0.0)) * f64::from(self.rate) / TICK as f64;
        let place = ((self.tick as f64 - age) / STRIDE as f64).clamp(0.0, newest as f64);
        let place = place.max(newest as f64 - (ENTRIES - 2) as f64);
        let below = place as u64;
        let above = (below + 1).min(newest);
        let entry = |i: u64| &self.history[i as usize % ENTRIES];
        entry(below).blend(entry(above), (place - below as f64) as f32)
    }

    /// The next event at or after `cursor` that is at least `delay` seconds old.
    pub fn next_event(&self, cursor: &mut u64, delay: f32) -> Option<Event> {
        *cursor = (*cursor).max(self.event_count.saturating_sub(EVENTS as u64));
        if *cursor >= self.event_count {
            return None;
        }
        let event = self.events[*cursor as usize % EVENTS];
        let due = event.tick as f64 + f64::from(delay.max(0.0) * self.rate) / TICK as f64;
        if due > self.tick as f64 {
            return None;
        }
        *cursor += 1;
        Some(event)
    }

    /// Where a listener who only now starts to listen at `delay` seconds should begin.
    pub fn event_cursor(&self, delay: f32) -> u64 {
        let mut cursor = 0;
        while self.next_event(&mut cursor, delay).is_some() {}
        cursor
    }
}

/// A camera that moves faster than this between two frames was cut, not flown, m/s.
/// Tuned by judgment.
const FASTEST_MOVE: f32 = 1_500.0;

fn is_cut(from: &Cue, to: &Cue) -> bool {
    let moved = [from.x - to.x, from.y - to.y, from.z - to.z].iter().map(|d| d * d).sum::<f32>().sqrt();
    moved > 4.0 + FASTEST_MOVE * to.dt || (from.indoors - to.indoors).abs() > 0.5
}

/// A jet that starts or stops within a frame does so by its power. Its pitch stays as it was.
fn keep_jet(from: &mut Cue, to: &mut Cue) {
    let copy = |to: &mut Cue, from: &Cue| (to.speed, to.pitch, to.diameter, to.separated) = (from.speed, from.pitch, from.diameter, from.separated);
    if to.power <= 0.0 {
        copy(to, from);
    } else if from.power <= 0.0 {
        copy(from, to);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(power: f32) -> Cue {
        Cue { dt: 0.016, power, ..Cue::default() }
    }

    #[test]
    fn history_is_read_at_the_moment_of_emission() {
        let mut timeline = Timeline::new(48_000.0);
        let ticks_per_second = 750;
        for tick in 0..5 * ticks_per_second {
            if tick % 12 == 0 {
                timeline.push(cue(if tick >= 2 * ticks_per_second { 1.0 } else { 0.0 }));
            }
            timeline.advance();
        }
        assert_eq!(timeline.read(3.05).power, 0.0);
        assert_eq!(timeline.read(2.95).power, 1.0);
        assert_eq!(timeline.read(0.0).power, 1.0);
    }

    #[test]
    fn events_wait_for_their_delay() {
        let mut timeline = Timeline::new(48_000.0);
        timeline.push(cue(0.0));
        timeline.push(Cue { igniter: 1.0, ..cue(0.0) });
        let mut cursor = 0;
        let mut heard = None;
        for tick in 0..2_000 {
            timeline.advance();
            if timeline.next_event(&mut cursor, 1.0).is_some() {
                heard = Some(tick);
            }
        }
        let heard = heard.unwrap();
        assert!((750..770).contains(&heard), "{heard}");
    }

    #[test]
    fn an_event_to_come_holds_back_nothing() {
        let mut timeline = Timeline::new(48_000.0);
        timeline.push(cue(0.0));
        // Two clacks of the valves, the second one later, and the igniter's pop in between.
        timeline.push(Cue { igniter: 1.0, phase: phase::IGNITION, ..cue(0.0) });
        let (mut cursor, mut heard) = (0, Vec::new());
        for tick in 0..200 {
            timeline.advance();
            while let Some(event) = timeline.next_event(&mut cursor, 0.0) {
                assert_eq!(event.tick, timeline.tick, "late by {} ticks", timeline.tick - event.tick);
                heard.push((tick, event.kind));
            }
        }
        assert_eq!(heard.iter().map(|h| h.1).collect::<Vec<_>>(), [EventKind::Valve, EventKind::IgniterPop, EventKind::Valve]);
        // Between 0.05 and 0.11 s.
        assert!((37..=83).contains(&(heard[2].0 - heard[0].0)), "{heard:?}");
    }

    #[test]
    fn a_sound_that_begins_in_the_middle_of_a_burn_has_no_start() {
        let burning = Cue { chamber: 1.0, igniter: 1.0, phase: phase::MAINSTAGE, outflow: 700.0, ..cue(1.0) };
        let mut timeline = Timeline::new(48_000.0);
        timeline.push(burning);
        for _ in 0..200 {
            timeline.advance();
        }
        assert_eq!(timeline.event_count, 0);
        assert!([0.0, 0.1, 3.0].iter().all(|delay| timeline.read(*delay).outflow == 700.0));
    }

    #[test]
    fn a_new_scene_waits_and_then_knows_nothing_of_the_last() {
        let mut timeline = Timeline::new(48_000.0);
        timeline.push(cue(1.0));
        timeline.advance();
        timeline.push(Cue { igniter: 1.0, ..cue(1.0) });
        for power in [2.0, 3.0] {
            timeline.push(Cue { scene: 5.0, ..cue(power) });
        }
        (0..100).for_each(|_| _ = timeline.advance());
        assert!(timeline.is_over() && timeline.read(0.0).power == 1.0 && timeline.event_count == 1);
        timeline.start_over();
        timeline.advance();
        assert!(!timeline.is_over() && timeline.event_count == 0);
        assert_eq!((timeline.read(0.0).power, timeline.read(3.0).power), (2.0, 2.0));
        (0..100).for_each(|_| _ = timeline.advance());
        assert_eq!((timeline.read(0.0).power, timeline.read(3.0).power), (3.0, 2.0));
    }

    #[test]
    fn an_engine_lights_once_however_slowly_it_dies() {
        let mut timeline = Timeline::new(48_000.0);
        let mut lit = 0;
        for tick in 0..6 * 750 {
            let t = tick as f32 / 750.0;
            if tick % 12 == 0 {
                let (chamber, phase) = if t < 2.0 { (t.min(1.0), phase::MAINSTAGE) } else { ((3.0 - t) / 4.0, phase::SHUTDOWN) };
                timeline.push(Cue { chamber: chamber.max(0.0), phase, ..cue(1.0) });
            }
            let before = timeline.event_count;
            timeline.advance();
            lit += (before..timeline.event_count).filter(|i| timeline.events[*i as usize % EVENTS].kind == EventKind::LightUp).count();
        }
        assert_eq!(lit, 1);
    }
}
