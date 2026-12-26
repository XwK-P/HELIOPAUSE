//! The first static firing, from arming to a safe stand.

use std::io::Write;

use helio_core::command::USUAL_TEST;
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

    fn limits(&self) -> Vec<Limit> {
        let plume = |f: fn(&helio_core::seen::EngineFx) -> f64| self.steady(|p| f(&p.seen.engines[0]));
        let thrust = plume(|e| e.plume.thrust);
        let flow = plume(|e| e.plume.mass_flow);
        let limit = |name, unit, value, low, high| Limit { name, unit, value, range: [low, high] };
        vec![
            limit("Thrust, main nozzle", "kN", thrust / 1e3, 89.6, 95.2),
            limit("Chamber pressure", "bar", plume(|e| e.chamber_pressure) / 1e5, 18.2, 19.8),
            limit("Mixture ratio", "", plume(|e| e.plume.mixture_ratio), 1.22, 1.38),
            limit("Nozzle flow", "kg/s", flow, 41.5, 45.0),
            limit("Impulse at sea level, main nozzle", "s", thrust / flow / 9.80665, 214.0, 222.0),
            limit("Turbine exhaust", "kg/s", plume(|e| e.turbine_exhaust), 0.58, 0.66),
            limit("Exit pressure", "bar", plume(|e| e.plume.exit_pressure) / 1e5, 1.0, 1.15),
            limit("Exit temperature", "K", plume(|e| e.plume.exit_temperature), 2000.0, 2250.0),
            limit("Exit Mach number", "", plume(|e| e.plume.exit_mach), 2.40, 2.50),
            limit("Exit velocity", "m/s", plume(|e| e.plume.exit_velocity), 2180.0, 2300.0),
        ]
    }

    /// Prints the result. With `check` it is false when a value is outside its range.
    pub fn report(&self, check: bool) -> bool {
        let mut good = true;
        for l in self.limits() {
            let inside = (l.range[0]..=l.range[1]).contains(&l.value);
            good &= inside;
            let verdict = if inside { "ok" } else { "OUTSIDE" };
            println!("{:34} {:9.3} {:5} {:>8} to {:<8} {verdict}", l.name, l.value, l.unit, l.range[0], l.range[1]);
        }
        let last = &self.rows[self.rows.len() - 1].view;
        for c in &last.callouts {
            println!("{:8.2} s  {}  {}", c.at.seconds(), c.speaker.title(), c.line);
        }
        println!("hash {:016x}", self.hash.0);
        good || !check
    }
}
