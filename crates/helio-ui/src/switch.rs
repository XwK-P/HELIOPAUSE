//! Committing to a firing in two movements: lift the guard, then throw the switch (game design 5.7).
//! The same key or button cuts a running engine off.

use helio_command::night::{Command, Event, EventKind};
use helio_view::night::{Step, View};

/// How long it takes to lift the guard, s.
pub const LIFT: f32 = 0.8;
/// A press this soon after throwing the switch is a slip of the finger, not a cutoff, s.
const SLIP: f32 = 0.6;

/// What the switch shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    /// Guard down, or partly lifted: 0 to 1.
    Guarded(f32),
    /// Guard up, switch off.
    Open,
    /// Switch thrown, count running.
    Count,
    Running,
    /// Nothing to press. The text says why.
    Wait(&'static str),
}

impl Face {
    /// What to do now, in a few words.
    pub fn prompt(self) -> &'static str {
        match self {
            Face::Guarded(_) => "Hold SPACE to arm",
            Face::Open => "Press SPACE to fire",
            Face::Count => "SPACE stops the count",
            Face::Running => "SPACE cuts off",
            Face::Wait(why) => why,
        }
    }

    pub fn button(self) -> &'static str {
        match self {
            Face::Guarded(_) => "ARM",
            Face::Open => "FIRE",
            Face::Count => "STOP",
            Face::Running => "CUTOFF",
            Face::Wait(_) => "SAFE",
        }
    }

    /// How far up the guard is, 0 to 1.
    pub fn guard(self) -> f32 {
        match self {
            Face::Guarded(lifted) => lifted,
            Face::Open | Face::Count | Face::Running => 1.0,
            Face::Wait(_) => 0.0,
        }
    }

    pub fn thrown(self) -> bool {
        matches!(self, Face::Count | Face::Running)
    }
}

/// Turns one key or button, held or not, into commands.
#[derive(Clone, Debug, Default)]
pub struct Switch {
    held: f32,
    was_down: bool,
    /// This press has done its work; the button must come up before it counts again.
    spent: bool,
    since_fire: f32,
}

impl Switch {
    pub fn update(&mut self, view: &View, down: bool, planned_seconds: f64, dt: f32) -> Option<Command> {
        let pressed = down && !self.was_down;
        self.was_down = down;
        self.since_fire += dt;
        if !down {
            self.spent = false;
            // A guard let go falls back.
            self.held = (self.held - 3.0 * dt).max(0.0);
        }
        if self.spent {
            return None;
        }
        match view.step {
            Step::Safe if down && view.buttons.arm.is_ok() => {
                self.held += dt;
                if self.held < LIFT {
                    return None;
                }
                self.spent = true;
                self.held = 0.0;
                Some(Command::Arm { seconds: planned_seconds })
            }
            Step::Armed if pressed && view.buttons.fire.is_ok() => {
                self.spent = true;
                self.since_fire = 0.0;
                Some(Command::Fire)
            }
            Step::Count | Step::Start | Step::Mainstage if pressed && self.since_fire > SLIP => {
                self.spent = true;
                Some(Command::Shutdown)
            }
            _ => None,
        }
    }

    pub fn face(&self, view: &View) -> Face {
        match view.step {
            Step::Safe => match view.buttons.arm {
                Ok(()) => Face::Guarded((self.held / LIFT).min(1.0)),
                Err(why) => Face::Wait(why.reason()),
            },
            Step::Armed => match view.buttons.fire {
                Ok(()) => Face::Open,
                Err(why) => Face::Wait(why.reason()),
            },
            Step::Count => Face::Count,
            Step::Start | Step::Mainstage => Face::Running,
            Step::Shutdown | Step::Cooldown => Face::Wait("The stand is being made safe"),
        }
    }
}

/// Why the last command was refused, if that is the latest news and it is fresh.
pub fn refusal(view: &View) -> Option<&'static str> {
    let Event { at, kind: EventKind::Refused { why, .. }, .. } = view.last_event()? else {
        return None;
    };
    (view.time.seconds() - at.seconds() < 3.0).then(|| why.reason())
}

/// `T−10.0` before the ignition command, `T+3.2` after.
pub fn test_clock(view: &View) -> Option<String> {
    let clock = view.clock?;
    let sign = if clock < 0.0 { '\u{2212}' } else { '+' };
    Some(format!("T{sign}{:.1}", clock.abs()))
}
