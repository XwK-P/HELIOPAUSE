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
        diameter,
        separated,
        outflow,
        chamber,
        shaft,
        igniter,
        chill,
        lazy,
        /// 0 to 1, how unevenly the engine burns while starting and stopping.
        rough,
        deluge,
        /// 0 to 1, water flashing to steam on hot steel.
        boil,
        vent,
        /// 0 to 1, nitrogen blowing the lines clear after shutdown.
        purge,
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
    /// The last chamber gas leaving after the valves close.
    Chuff,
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
    /// Unburned propellant gathered in the chamber and nozzle, kg.
    pooled: f32,
    heat: f32,
    purge: f32,
    purge_left: f32,
    /// Seconds since the engine last burned.
    since_fire: f32,
}

impl Default for Stand {
    fn default() -> Self {
        Stand {
            chance: Noise::new(77),
            phase: phase::OFF,
            igniter_lit: false,
            burning: false,
            pooled: 0.0,
            heat: 0.0,
            purge: 0.0,
            purge_left: 0.0,
            since_fire: 1.0e3,
        }
    }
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
    stand: Stand,
    tick_seconds: f32,
    rate: f32,
}

impl Timeline {
    pub fn new(rate: f32) -> Self {
        Timeline {
            history: vec![Emission::default(); ENTRIES].into_boxed_slice(),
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

    /// Moves one tick on. Returns true when the listener has just been put somewhere else.
    pub fn advance(&mut self) -> bool {
        self.tick += 1;
        self.elapsed += self.tick_seconds;
        let mut cut = false;
        if self.elapsed >= self.length && self.pending_count > 0 {
            self.from = if self.length == 0.0 { self.pending[0] } else { self.to };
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
        let emission = self.emit();
        if self.tick.is_multiple_of(STRIDE) {
            self.history[(self.tick / STRIDE) as usize % ENTRIES] = emission;
        }
        cut
    }

    fn emit(&mut self) -> Emission {
        let (now, dt, rate) = (self.now, self.tick_seconds, self.rate);
        let stand = &mut self.stand;
        let burn = smoothstep(0.1, 0.6, now.chamber);
        stand.heat += (burn - stand.heat) * reach(if burn > stand.heat { 2.5 } else { 11.0 }, rate);
        stand.purge_lines(now.chamber, dt, rate);
        let changing = stand.phase != phase::MAINSTAGE;
        let unsteady = smoothstep(0.005, 0.1, now.chamber) * (1.0 - smoothstep(0.6, 0.92, now.chamber));
        let emission = Emission {
            power: now.power,
            speed: now.speed,
            diameter: now.diameter,
            separated: now.separated,
            outflow: now.outflow,
            chamber: now.chamber,
            shaft: now.shaft,
            igniter: now.igniter,
            chill: now.chill,
            lazy: now.lazy,
            rough: if changing { unsteady } else { 0.0 },
            deluge: now.deluge,
            boil: stand.heat * smoothstep(0.0, 80.0, now.deluge),
            vent: now.vent,
            purge: stand.purge,
        };
        self.light_and_stop(&now);
        self.pop_and_tick(&now);
        emission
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
        if now.igniter > 0.2 && !self.stand.igniter_lit {
            self.stand.igniter_lit = true;
            self.record(EventKind::IgniterPop, 1.0);
        } else if now.igniter < 0.05 {
            self.stand.igniter_lit = false;
        }
        let stand = &mut self.stand;
        stand.since_fire += dt;
        if !stand.burning {
            stand.pooled += (now.lazy - 2.0 * stand.pooled) * dt;
        }
        if now.chamber > 0.03 && !stand.burning {
            let strength = 0.22 + 0.78 * (stand.pooled / 1.5).min(1.0);
            stand.burning = true;
            stand.pooled = 0.0;
            self.record(EventKind::LightUp, strength);
        } else if now.chamber < 0.12 && stand.burning && stand.phase == phase::SHUTDOWN {
            stand.burning = false;
            stand.since_fire = 0.0;
            self.record(EventKind::Chuff, 1.0);
        }
    }

    fn pop_and_tick(&mut self, now: &Cue) {
        let dt = self.tick_seconds;
        let stand = &mut self.stand;
        // Pops need unburned propellant and something to light it.
        let lit = now.igniter.max(smoothstep(0.02, 0.1, now.chamber)).max((-stand.since_fire / 1.5).exp());
        let pops = 7.0 * lit * (now.lazy / 1.5).min(1.0);
        if stand.chance.unit() < pops * dt {
            let strength = stand.chance.between(0.1, 0.6);
            self.record(EventKind::Pop, strength);
        }
        let stand = &mut self.stand;
        let cooling = if !stand.burning && stand.since_fire > 1.2 { 3.2 * stand.heat } else { 0.0 };
        let frost = if stand.burning { 0.0 } else { 0.5 * (now.chill + 4.0 * now.vent).min(1.0) };
        if stand.chance.unit() < (cooling + frost) * dt {
            let strength = stand.chance.between(0.15, if cooling > 0.1 { 1.0 } else { 0.4 });
            self.record(EventKind::Tick, strength);
        }
    }

    fn record(&mut self, kind: EventKind, strength: f32) {
        self.record_later(kind, strength, 0.0);
    }

    fn record_later(&mut self, kind: EventKind, strength: f32, seconds: f32) {
        let tick = self.tick + (seconds / self.tick_seconds) as u64;
        self.events[self.event_count as usize % EVENTS] = Event { tick, kind, strength };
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
const FASTEST_MOVE: f32 = 1_500.0;

fn is_cut(from: &Cue, to: &Cue) -> bool {
    let moved = [from.x - to.x, from.y - to.y, from.z - to.z].iter().map(|d| d * d).sum::<f32>().sqrt();
    moved > 4.0 + FASTEST_MOVE * to.dt || (from.indoors - to.indoors).abs() > 0.5
}

/// A jet that starts or stops within a frame does so by its power. Its pitch stays as it was.
fn keep_jet(from: &mut Cue, to: &mut Cue) {
    let copy = |to: &mut Cue, from: &Cue| (to.speed, to.diameter, to.separated) = (from.speed, from.diameter, from.separated);
    if to.power <= 0.0 {
        copy(to, from);
    } else if from.power <= 0.0 {
        copy(from, to);
    }
}

impl Stand {
    fn purge_lines(&mut self, chamber: f32, dt: f32, rate: f32) {
        let closed = chamber < 0.12 && self.phase != phase::SPOOL && self.phase != phase::IGNITION;
        if chamber > 0.5 {
            self.purge_left = 3.2;
        } else if closed {
            self.purge_left = (self.purge_left - dt).max(0.0);
        }
        let open = closed && self.purge_left > 0.0;
        let target = if open { 1.0 } else { 0.0 };
        self.purge += (target - self.purge) * reach(if open { 0.06 } else { 0.7 }, rate);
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
}
