//! What can go wrong with hardware, by name (docs/design/record/03-the-log.md, section 3.8). The names and sentences that a player
//! reads are text of the packs.

use helio_math::digest::Digest;
use helio_math::state::Hashed;

/// A row of the failure table (docs/simulation/10, section 7), F01 and on. The program and the log know it by its number or its
/// id, and both are frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mechanism(u8);

const IDS: [&str; 85] = [
    "pump-bearing-worn",
    "turbine-blades",
    "pump-overspeed",
    "chug",
    "chamber-ringing",
    "wall-burn-through",
    "hard-start",
    "no-ignition",
    "nozzle-side-load",
    "motor-joint-leak",
    "motor-case-burst",
    "tank-overpressure",
    "gas-bottle-burst",
    "valve-fault",
    "thruster-stuck-on",
    "catalyst-decayed",
    "ion-grids-worn",
    "reactor-overheated",
    "tank-burst",
    "shell-buckled",
    "fitting-broken",
    "tank-crack",
    "pogo",
    "stages-stuck",
    "panel-torn-off",
    "shaken-loose",
    "heat-shield-breached",
    "debris-strike",
    "loss-of-control-in-air",
    "parachute-failed",
    "lightning-strike",
    "gimbal-jammed",
    "wheel-seized",
    "star-tracker-blinded",
    "sensor-fault",
    "number-out-of-range",
    "unit-mismatch",
    "script-overrun",
    "radio-failed",
    "coolant-pump-failed",
    "coolant-loop-punctured",
    "propellant-line-frozen",
    "battery-runaway",
    "solar-wing-stuck",
    "short-circuit",
    "heater-switch-welded",
    "propellant-cooling-failed",
    "cabin-leak",
    "co2-removal-stopped",
    "cabin-fan-failed",
    "cabin-fire",
    "suit-fault",
    "crew-slip",
    "computer-upset",
    "latch-up",
    "electronics-dose",
    "static-discharge",
    "landing-leg-collapsed",
    "tip-over",
    "dust-fouling",
    "docking-latch-failed",
    "digging-machine-worn",
    "gas-plant-contaminated",
    "orbital-joint-weak",
    "spin-imbalance",
    "magnet-quench",
    "fusion-wall-brittle",
    "bow-pierced",
    "small-impact-hole",
    "tracked-collision",
    "pad-wrecked",
    "touchdown-damage",
    "burner-flameout",
    "gas-below-regulation",
    "tether-broken",
    "launch-coil-overheated",
    "crop-lost",
    "fusion-wall-overheated",
    "sail-torn",
    "radiator-worn-through",
    "drive-heating-failed",
    "pulse-store-failed",
    "fuel-scoop-overheated",
    "capsule-floats-over",
    "vehicle-sunk",
];

impl Mechanism {
    pub fn all() -> impl Iterator<Item = Mechanism> {
        (1..).zip(IDS).map(|(number, _)| Mechanism(number))
    }

    /// 1 for F01. Nothing if the table has no such row.
    pub fn from_number(number: u8) -> Option<Mechanism> {
        (1..=IDS.len()).contains(&usize::from(number)).then_some(Mechanism(number))
    }

    pub fn from_id(id: &str) -> Option<Mechanism> {
        Mechanism::all().find(|mechanism| mechanism.id() == id)
    }

    pub fn number(self) -> u8 {
        self.0
    }

    pub fn id(self) -> &'static str {
        IDS[usize::from(self.0) - 1]
    }
}

impl Hashed for Mechanism {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.0));
    }
}
