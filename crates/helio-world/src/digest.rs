//! The World's fingerprint. Every field is named, so a new one cannot be forgotten.

use helio_command::night::{Command, CutoffCause, EventKind};
use helio_math::digest::Digest;
use helio_time::SimTime;

use crate::{Line, Site, Stage, Stand, World};

impl World {
    pub fn digest(&self) -> u64 {
        let World { clock, seed, site, stand, attended, waiting, next_number, events, event_count, said, said_count } = self;
        let mut d = Digest::default();
        d.word(clock.0 as u64);
        d.word(*seed);
        let Site { pressure, temperature, relative_humidity, wind } = site;
        d.numbers(&[*pressure, *temperature, *relative_humidity, wind[0], wind[1]]);
        stand.digest(&mut d);
        d.word(attended.map_or(0, |s| s.0));
        for ((at, source, number), command) in waiting {
            d.word(at.0 as u64);
            d.word(source.0 as u64);
            d.word(*number);
            take_command(&mut d, command);
        }
        for (source, number) in next_number {
            d.word(source.0 as u64);
            d.word(*number);
        }
        d.word(*event_count);
        d.word(*said_count);
        for e in events {
            d.word(e.number);
            d.word(e.at.0 as u64);
            take_event(&mut d, &e.kind);
        }
        for s in said {
            d.word(s.number);
            d.word(s.at.0 as u64);
            take_line(&mut d, &s.line);
        }
        d.finish()
    }
}

fn take_command(d: &mut Digest, command: &Command) {
    let words = match *command {
        Command::Attend(stand) => [1, stand.0],
        Command::Arm { seconds } => [2, seconds.to_bits()],
        Command::Fire => [3, 0],
        Command::Shutdown => [4, 0],
        Command::SetFloodlights(b) => [5, b.to_bits()],
        Command::SetDeluge(on) => [6, on as u64],
    };
    for w in words {
        d.word(w);
    }
}

fn take_event(d: &mut Digest, kind: &EventKind) {
    let words = match *kind {
        EventKind::Refused { ref cmd, why } => {
            take_command(d, cmd);
            [1, why as u64]
        }
        EventKind::Armed => [2, 0],
        EventKind::CountStarted => [3, 0],
        EventKind::StoodDown => [4, 0],
        EventKind::DelugeOn => [5, 0],
        EventKind::TanksPressurized => [6, 0],
        EventKind::IgniterLit => [7, 0],
        EventKind::MainValvesOpen => [8, 0],
        EventKind::ChamberLit => [9, 0],
        EventKind::Mainstage => [10, 0],
        EventKind::Cutoff(cause) => [11, cause as u64],
        EventKind::ValvesClosed => [12, 0],
        EventKind::PurgeStarted => [13, 0],
        EventKind::DelugeOff => [14, 0],
        EventKind::StandSafe => [15, 0],
    };
    for w in words {
        d.word(w);
    }
}

fn take_line(d: &mut Digest, line: &Line) {
    let result = |seconds: u32, cause: CutoffCause, good: bool| u64::from(seconds) << 8 | (cause as u64) << 1 | u64::from(good);
    let words = match *line {
        Line::StandClear => [1, 0],
        Line::RecordersOn => [2, 0],
        Line::Number(n) => [3, u64::from(n)],
        Line::Ignition => [4, 0],
        Line::Mainstage => [5, 0],
        Line::Shutdown => [6, 0],
        Line::Result { seconds, cause, good } => [7, result(seconds, cause, good)],
        Line::Stopped => [8, 0],
    };
    for w in words {
        d.word(w);
    }
}

impl Stand {
    fn digest(&self, d: &mut Digest) {
        #[rustfmt::skip]
        let Stand {
            id, stage, planned_seconds, mainstage_seconds, tests, last_clock, floodlights, deluge_by_hand, deluge_valve,
            built, engine, tanks, peroxide,
        } = self;
        let none = SimTime::ZERO;
        let (tag, at, cause) = match *stage {
            Stage::Safe => (0, none, 0),
            Stage::Armed => (1, none, 0),
            Stage::Count { t_zero } => (2, t_zero, 0),
            Stage::Firing { t_zero } => (3, t_zero, 0),
            Stage::Stopping { since, cause } => (4, since, cause as u64),
            Stage::Cooldown { since } => (5, since, 0),
        };
        for w in [id.0, tag, at.0 as u64, cause, *tests as u64, *deluge_by_hand as u64, last_clock.is_some() as u64] {
            d.word(w);
        }
        d.numbers(&[*planned_seconds, *mainstage_seconds, last_clock.unwrap_or(0.0), *floodlights, *deluge_valve, *peroxide]);
        built.digest(d);
        engine.digest(d);
        for t in tanks {
            t.digest(d);
        }
    }
}
