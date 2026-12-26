//! The World's fingerprint. Every field is named, so a new one cannot be forgotten.

use helio_command::Command;
use helio_math::digest::Digest;
use helio_time::SimTime;

use crate::{Site, Stage, Stand, World};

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
        for at in events.iter().map(|e| e.at).chain(said.iter().map(|s| s.at)) {
            d.word(at.0 as u64);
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

impl Stand {
    fn digest(&self, d: &mut Digest) {
        let Stand { id, stage, planned_seconds, mainstage_seconds, tests, last_clock, .. } = self;
        let Stand { floodlights, deluge_by_hand, deluge_valve, built, engine, tanks, peroxide, .. } = self;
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
