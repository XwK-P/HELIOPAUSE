//! The first static firing, from arming to a safe stand.

use std::io::Write;

use helio_core::command::USUAL_TEST;
use helio_core::seen::EngineFx;
use helio_core::view::{Channel, Step, ValveId, View};
use helio_core::{Command, Published, Runner, SimTime, SourceId, Stamped, StateHash, World};

/// Seconds from arming to pressing Fire, and from cutoff to the end of the trace.
const BEFORE: i64 = 5;
const AFTER: f64 = 15.0;
const COUNT: f64 = 10.0;

pub struct Test {
    pub seconds: f64,
    pub seed: u64,
}

impl Default for Test {
    fn default() -> Test {
        Test { seconds: USUAL_TEST, seed: 1 }
    }
}

pub struct Trace {
    rows: Vec<Published>,
    hash: StateHash,
}

impl Test {
    pub fn run(&self) -> Result<Trace, String> {
        let mut runner = Runner::new(World::night_stand(self.seed));
        let orders = [(1000, Command::Arm { seconds: self.seconds }), (1000 * (1 + BEFORE), Command::Fire)];
        for (seq, (ms, cmd)) in orders.into_iter().enumerate() {
            let order = Stamped { at: SimTime::from_millis(ms), source: SourceId::PLAYER, seq: seq as u64, cmd };
            runner.apply(order).map_err(|e| format!("{cmd:?} was turned away: {e:?}"))?;
        }
        let end = 1.0 + BEFORE as f64 + COUNT + self.seconds + AFTER;
        let steps = (end * 100.0) as i64;
        let mut rows = Vec::with_capacity(steps as usize);
        for k in 1..=steps {
            runner.advance(SimTime::from_millis(10 * k));
            rows.push(runner.publish());
        }
        if rows.last().is_some_and(|p| p.view.tests == 0) {
            return Err(format!("The stand refused a test of {} s.", self.seconds));
        }
        Ok(Trace { rows, hash: runner.hash() })
    }
}

fn row(p: &Published) -> Vec<(&'static str, f64)> {
    let (e, stand, view) = (&p.seen.engines[0], &p.seen.stand, &p.view);
    let read = |c| view.reading(c).map_or(f64::NAN, |r| r.value);
    let open = |id| view.valves.iter().find(|v| v.id == id).map_or(f64::NAN, |v| v.open);
    vec![
        ("time_s", p.seen.time.seconds()),
        ("test_clock_s", view.clock.unwrap_or(f64::NAN)),
        ("chamber_bar", e.chamber_pressure / 1e5),
        ("chamber_share", e.chamber),
        ("thrust_kn", e.plume.thrust / 1e3),
        ("pump_share", e.shaft_speed),
        ("nozzle_kg_s", e.plume.mass_flow),
        ("mixture", e.plume.mixture_ratio),
        ("soot", e.plume.soot_fraction),
        ("tail_off_s", e.plume.tail_off),
        ("separation_radius_m", e.plume.separation_radius),
        ("exit_bar", e.plume.exit_pressure / 1e5),
        ("exit_mach", e.plume.exit_mach),
        ("exit_k", e.plume.exit_temperature),
        ("exit_m_s", e.plume.exit_velocity),
        ("igniter", e.igniter),
        ("lazy_kg_s", e.lazy_flow),
        ("turbine_exhaust_kg_s", e.turbine_exhaust),
        ("chill_kg_s", e.chill_flow),
        ("throat_wall_k", e.wall_temperature[0]),
        ("lip_wall_k", e.wall_temperature[1]),
        ("deluge_kg_s", stand.deluge_flow),
        ("vent_kg_s", stand.tank_vent),
        ("oxygen_valve", open(ValveId::MainOxygen)),
        ("alcohol_valve", open(ValveId::MainAlcohol)),
        ("peroxide_valve", open(ValveId::Peroxide)),
        ("read_chamber_bar", read(Channel::ChamberPressure) / 1e5),
        ("read_thrust_kn", read(Channel::Thrust) / 1e3),
        ("read_oxygen_kg_s", read(Channel::OxygenFlow)),
        ("read_alcohol_kg_s", read(Channel::AlcoholFlow)),
        ("read_oxygen_tank_bar", read(Channel::OxygenTankPressure) / 1e5),
        ("read_oxygen_level", read(Channel::OxygenLevel)),
        ("read_alcohol_level", read(Channel::AlcoholLevel)),
    ]
}

/// A steady value and the range it must lie in.
struct Limit {
    name: &'static str,
    unit: &'static str,
    value: f64,
    range: [f64; 2],
}

impl Trace {
    pub fn write(&self, path: &str) -> std::io::Result<()> {
        if let Some(folder) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
        let names: Vec<_> = row(&self.rows[0]).iter().map(|c| c.0).collect();
        writeln!(out, "step,{}", names.join(","))?;
        for p in &self.rows {
            write!(out, "{:?}", p.view.step)?;
            for (_, value) in row(p) {
                if value.is_nan() { write!(out, ",")? } else { write!(out, ",{value:.5}")? }
            }
            writeln!(out)?;
        }
        out.flush()
    }

    /// Mean over full thrust, leaving out the first two seconds.
    fn steady(&self, value: impl Fn(&Published) -> f64) -> f64 {
        let settled = |v: &View| v.step == Step::Mainstage && v.mainstage_seconds > 2.0;
        let picked: Vec<f64> = self.rows.iter().filter(|p| settled(&p.view)).map(value).collect();
        picked.iter().sum::<f64>() / picked.len() as f64
    }

    /// Seconds from the ignition command, or from cutoff, until chamber pressure passes a share of rated.
    fn passes(&self, from: Step, share: f64) -> f64 {
        let clock = |p: &Published| p.seen.time.seconds();
        let first = |step| self.rows.iter().position(|p| p.view.step == step);
        let Some(begin) = first(from) else { return f64::NAN };
        let rising = from == Step::Start;
        let there = |p: &&Published| (p.seen.engines[0].chamber >= share) == rising;
        // The step that carries the command out still shows the state it had.
        self.rows[begin..].iter().find(there).map_or(f64::NAN, |p| clock(p) - clock(&self.rows[begin]))
    }

    fn impulse_after_cutoff(&self) -> f64 {
        let ending = self.rows.iter().filter(|p| p.view.step == Step::Shutdown);
        ending.map(|p| 0.01 * p.seen.engines[0].plume.thrust).sum()
    }

    /// FIR-V7 and FIR-V8 of missions/first-static-firing.md.
    fn limits(&self) -> Vec<Limit> {
        let engine = |f: fn(&EngineFx) -> f64| self.steady(|p| f(&p.seen.engines[0]));
        let limit = |name, unit, value, expected: f64, allowed: f64| Limit { name, unit, value, range: [expected - allowed, expected + allowed] };
        let thrust = engine(|e| e.plume.thrust);
        vec![
            limit("Thrust, main nozzle", "kN", thrust / 1e3, 93.0, 0.93),
            limit("Propellant flow", "kg/s", engine(|e| e.plume.mass_flow), 44.9, 0.449),
            limit("Exit pressure", "atm", engine(|e| e.plume.exit_pressure) / 101_325.0, 0.767, 0.038),
            limit("Expanded jet speed", "m/s", engine(|e| e.plume.expanded().speed), 2275.0, 68.0),
            limit("Throat wall at the end", "K", self.last_wall(), 832.0, 10.0),
            limit("Command to 90%", "s", self.passes(Step::Start, 0.9), 1.07, 0.05),
            limit("Cutoff to half pressure", "s", self.passes(Step::Shutdown, 0.5), 0.91, 0.1),
            limit("Cutoff to 10%", "s", self.passes(Step::Shutdown, 0.1), 2.04, 0.1),
            limit("Impulse after cutoff", "s", self.impulse_after_cutoff() / thrust, 0.86, 0.086),
        ]
    }

    fn last_wall(&self) -> f64 {
        let burning = self.rows.iter().rfind(|p| p.view.step == Step::Mainstage);
        burning.map_or(f64::NAN, |p| p.seen.engines[0].wall_temperature[0])
    }

    /// Prints the result. With `check` it is false when a value is outside its range.
    pub fn report(&self, check: bool) -> bool {
        let mut good = true;
        for l in self.limits() {
            let inside = (l.range[0]..=l.range[1]).contains(&l.value);
            good &= inside;
            let verdict = if inside { "ok" } else { "OUTSIDE" };
            println!("{:26} {:9.3} {:5} {:9.3} to {:<9.3} {verdict}", l.name, l.value, l.unit, l.range[0], l.range[1]);
        }
        let last = &self.rows[self.rows.len() - 1].view;
        for c in &last.callouts {
            println!("{:8.2} s  {}  {}", c.at.seconds(), c.speaker.title(), c.line);
        }
        println!("hash {:016x}", self.hash.0);
        good || !check
    }
}
