//! The lunar module on four legs, step by step as SRF-M3 and SRF-M4 say it. The ground is a plane with its normal along z, and
//! x goes downhill. In the axes of the vehicle z is up.

use helio_math::digest::Digest;
use helio_math::{DVec3, PI, clamp, cos, max, min, sin, sqrt};

use crate::soil::{HALF, SOILS, Soil};
use crate::{Sheet, list};

const DT: f64 = 1e-3;
const STEPS: u32 = 4000;
const GRAVITY: f64 = 1.62;
const MASS: f64 = 7063.5;
const INERTIA: DVec3 = DVec3::new(20_800.0, 17_409.0, 16_492.0);
/// Center of mass above the pads, m.
const HEIGHT: f64 = 3.62;
const PAD: f64 = 24.6;
/// Springs of a strut and of the ground, N/m.
const KS: f64 = 4.0e6;
const KU: f64 = 8.0e6;
/// Joint of the side struts on the main strut, m from the pad.
const JOINT: f64 = 1.257;
const NONE: f64 = 1e12;
/// How far a strut crushes at which load, m and N.
const MAIN: [(f64, f64); 2] = [(0.254, 20_017.0), (0.812, 42_358.0)];
const SIDE_IN: [(f64, f64); 1] = [(0.305, 20_017.0)];
const SIDE_OUT: [(f64, f64); 2] = [(0.102, 2_224.0), (0.407, 22_241.0)];

fn crush(stages: &[(f64, f64)], stroke: f64) -> f64 {
    stages.iter().find(|(end, _)| stroke < *end).map_or(NONE, |(_, load)| *load)
}

fn unit(v: DVec3) -> DVec3 {
    v * (1.0 / v.length())
}

/// A rotation as a quaternion, w first.
#[derive(Clone, Copy)]
struct Turn(f64, DVec3);

impl Turn {
    fn about(axis: DVec3, angle: f64) -> Turn {
        Turn(cos(angle / 2.0), axis * sin(angle / 2.0))
    }

    /// This one after the other.
    fn after(self, o: Turn) -> Turn {
        Turn(self.0 * o.0 - self.1.dot(o.1), o.1 * self.0 + self.1 * o.0 + self.1.cross(o.1))
    }

    fn normalized(self) -> Turn {
        let size = 1.0 / sqrt(self.0 * self.0 + self.1.length_squared());
        Turn(self.0 * size, self.1 * size)
    }

    fn turn(self, v: DVec3) -> DVec3 {
        let t = self.1.cross(v) * 2.0;
        v + t * self.0 + self.1.cross(t)
    }

    fn back(self, v: DVec3) -> DVec3 {
        Turn(self.0, -self.1).turn(v)
    }
}

struct Leg {
    /// In the axes of the vehicle: the top of the main strut, the tops of the side struts, and the pad when unloaded.
    top: DVec3,
    sides: [DVec3; 2],
    rest: DVec3,
    /// The pad and its speed, and the place on the ground it is stuck to.
    x: DVec3,
    v: DVec3,
    anchor: DVec3,
    is_down: bool,
    had_touched: bool,
    main: f64,
    side_in: [f64; 2],
    side_out: [f64; 2],
    slid: f64,
}

struct Lander<'a> {
    soil: &'a Soil,
    g: DVec3,
    x: DVec3,
    v: DVec3,
    spin: DVec3,
    turn: Turn,
    legs: Vec<Leg>,
}

/// Slope and the vehicle's heading and tilt in degrees, speeds sideways and down in m/s.
struct Case {
    name: &'static str,
    soil: usize,
    slope: f64,
    heading: f64,
    tilt: f64,
    sideways: f64,
    down: f64,
}

#[rustfmt::skip]
const CASES: [Case; 4] = [
    Case { name: "a landing at the design corner", soil: 0, slope: 12.0, heading: 45.0, tilt: 0.0, sideways: 1.22, down: 2.13 },
    Case { name: "a tilted landing leg first", soil: 0, slope: 12.0, heading: 0.0, tilt: 6.0, sideways: 1.22, down: 2.13 },
    Case { name: "a hard landing on a soft spot", soil: 1, slope: 5.0, heading: 20.0, tilt: -4.0, sideways: 0.5, down: 3.05 },
    Case { name: "a landing in wet clay", soil: 7, slope: 0.0, heading: 10.0, tilt: 3.0, sideways: 0.3, down: 1.0 },
];

impl Lander<'_> {
    fn new(case: &Case) -> Lander<'static> {
        let radians = PI / 180.0;
        let (slope, y, z) = (case.slope * radians, DVec3::new(0.0, 1.0, 0.0), DVec3::new(0.0, 0.0, 1.0));
        let turn = Turn::about(y, -slope).after(Turn::about(z, case.heading * radians)).after(Turn::about(y, case.tilt * radians));
        let v = DVec3::new(case.sideways * cos(slope) + case.down * sin(slope), 0.0, case.sideways * sin(slope) - case.down * cos(slope));
        let legs = (0..4).map(|n| {
            let angle = f64::from(n) * PI / 2.0;
            let (out, across) = (DVec3::new(cos(angle), sin(angle), 0.0), DVec3::new(-sin(angle), cos(angle), 0.0));
            let side = |far: f64| out * 2.996 + across * far + z * (1.19 - HEIGHT);
            let (rest, top) = (out * 4.242 - z * HEIGHT, out * 3.061 + z * (2.874 - HEIGHT));
            let zero = DVec3::ZERO;
            Leg {
                top,
                sides: [side(1.1195), side(-1.1195)],
                rest,
                x: zero,
                v,
                anchor: zero,
                is_down: false,
                had_touched: false,
                main: 0.0,
                side_in: [0.0; 2],
                side_out: [0.0; 2],
                slid: 0.0,
            }
        });
        let mut legs: Vec<Leg> = legs.collect();
        // The lowest pad starts just above the ground.
        let lowest = legs.iter().map(|leg| turn.turn(leg.rest).z).fold(f64::INFINITY, min);
        let x = DVec3::new(0.0, 0.0, 1e-6 - lowest);
        legs.iter_mut().for_each(|leg| leg.x = x + turn.turn(leg.rest));
        let g = DVec3::new(GRAVITY * sin(slope), 0.0, -GRAVITY * cos(slope));
        Lander { soil: &SOILS[case.soil], g, x, v, spin: DVec3::ZERO, turn, legs }
    }

    fn step(&mut self) {
        let spin = self.turn.turn(self.spin);
        let (mut force, mut torque) = (DVec3::ZERO, DVec3::ZERO);
        for leg in &mut self.legs {
            let arm = leg.x - self.x;
            let f = leg.step(self.soil, self.g, self.turn, arm, self.v + spin.cross(arm));
            force += f;
            torque += arm.cross(f);
        }
        let hull = MASS - 4.0 * PAD;
        self.v += (force * (1.0 / hull) + self.g) * DT;
        let w = self.spin;
        let momentum = DVec3::new(INERTIA.x * w.x, INERTIA.y * w.y, INERTIA.z * w.z);
        let rest = self.turn.back(torque) - w.cross(momentum);
        self.spin += DVec3::new(rest.x / INERTIA.x, rest.y / INERTIA.y, rest.z / INERTIA.z) * DT;
        self.x += self.v * DT;
        let rate = self.spin.length();
        if rate > 0.0 {
            self.turn = self.turn.after(Turn::about(self.spin * (1.0 / rate), rate * DT)).normalized();
        }
    }

    /// Every number of its state.
    fn state(&self) -> Vec<(String, Vec<f64>)> {
        let mut all = vec![
            ("hull".to_string(), list(&[self.x, self.v, self.spin])),
            ("turn".to_string(), vec![self.turn.0, self.turn.1.x, self.turn.1.y, self.turn.1.z]),
        ];
        for (n, leg) in self.legs.iter().enumerate() {
            all.push((format!("leg {n}, pad, speed, anchor and rest"), list(&[leg.x, leg.v, leg.anchor, leg.rest])));
            let [i0, i1] = leg.side_in;
            let [o0, o1] = leg.side_out;
            all.push((format!("leg {n}, strokes, slide and contact"), vec![leg.main, i0, i1, o0, o1, leg.slid, f64::from(u8::from(leg.is_down))]));
        }
        all
    }
}

impl Leg {
    /// One step of the pad, with its place from the center of mass and the speed of the hull there. The load on the hull.
    fn step(&mut self, soil: &Soil, g: DVec3, turn: Turn, arm: DVec3, hull: DVec3) -> DVec3 {
        let share = MASS / 4.0;
        let (cs, cu, inertia) = (sqrt(KS * share), sqrt(KU * share), PAD / DT);
        self.touch();
        let on = if self.is_down { 1.0 } else { 0.0 };
        let bend = arm - turn.turn(self.rest);
        let pushed = self.v * inertia + g * PAD + (self.anchor - self.x) * (on * KU) - bend * KS + hull * cs;
        let trial = pushed * (1.0 / (inertia + cs + on * cu));
        let wanted = bend * KS + (trial - hull) * cs;
        let stiff = (KS + cs / DT) * (inertia + on * cu) / (inertia + cs + on * cu);
        let load = self.give(turn, arm, wanted, stiff);
        let next = self.v + (g - load * (1.0 / PAD)) * DT;
        let ground = if self.is_down { self.ground(soil, next, cu) } else { DVec3::ZERO };
        self.is_down &= self.x.z <= self.anchor.z;
        self.v += ((ground - load) * (1.0 / PAD) + g) * DT;
        self.x += self.v * DT;
        load
    }

    /// Whether it meets the ground, or its own footprint.
    fn touch(&mut self) {
        let away = DVec3::new(self.x.x - self.anchor.x, self.x.y - self.anchor.y, 0.0);
        let surface = if self.had_touched && away.length_squared() < HALF * HALF { self.anchor.z } else { 0.0 };
        if !self.is_down && self.x.z < surface {
            self.anchor = DVec3::new(self.x.x, self.x.y, surface);
            self.is_down = true;
            self.had_touched = true;
        }
    }

    /// Splits the load between the struts. What a strut can't bear crushes it. The load that is left.
    fn give(&mut self, turn: Turn, arm: DVec3, wanted: DVec3, stiff: f64) -> DVec3 {
        let up = turn.turn(self.top) - arm;
        let length = up.length();
        let a = up * (1.0 / length);
        let d = max(JOINT - self.main, 0.2);
        let joint = arm + a * d;
        let across = self.sides.map(|side| {
            let u = unit(turn.turn(side) - joint);
            u - a * u.dot(a)
        });
        let lever = length / (length - d);
        let along = wanted.dot(a);
        let rest = wanted - a * along;
        // C1 u1 + C2 u2 = lever × rest, in the plane across the strut.
        let [u1, u2] = across;
        let (g11, g12, g22) = (u1.dot(u1), u1.dot(u2), u2.dot(u2));
        let (b1, b2) = (lever * rest.dot(u1), lever * rest.dot(u2));
        let det = g11 * g22 - g12 * g12;
        let side = [(g22 * b1 - g12 * b2) / det, (g11 * b2 - g12 * b1) / det];
        let bears = [0, 1].map(|n| clamp(side[n], -crush(&SIDE_OUT, self.side_out[n]), crush(&SIDE_IN, self.side_in[n])));
        let load = a * min(along, crush(&MAIN, self.main)) + (u1 * bears[0] + u2 * bears[1]) * (1.0 / lever);
        let moved = (wanted - load) * (1.0 / stiff);
        self.rest += turn.back(moved);
        let stroke = moved.dot(a);
        self.main += stroke;
        let sideways = moved - a * stroke;
        for n in [0, 1] {
            if side[n] != bears[n] {
                let grown = sideways.dot(across[n]) / lever;
                self.side_in[n] += max(grown, 0.0);
                self.side_out[n] += max(-grown, 0.0);
            }
        }
        load
    }

    /// The push of the ground. The anchor sinks and slides where the soil can't hold it.
    fn ground(&mut self, soil: &Soil, next: DVec3, cu: f64) -> DVec3 {
        let beta = 1.0 + cu * DT / PAD;
        let stiff = (KU + cu / DT) / beta;
        let spring = ((self.anchor - self.x) * KU - next * cu) * (1.0 / beta);
        let depth = max(-self.anchor.z, 0.0);
        let (most, slope) = soil.bearing(depth, -next.z);
        let sunk = if spring.z > most { (spring.z - most) / (stiff + slope) } else { 0.0 };
        let normal = max(spring.z - stiff * sunk, 0.0);
        self.anchor.z -= sunk;
        let flat = DVec3::new(spring.x, spring.y, 0.0);
        let (size, hold) = (flat.length(), soil.grip(depth, normal, GRAVITY));
        let kept = if size > hold { hold / size } else { 1.0 };
        let slip = flat * ((1.0 - kept) / stiff);
        self.anchor = self.anchor - slip;
        self.slid += slip.length();
        DVec3::new(flat.x * kept, flat.y * kept, normal)
    }
}

pub fn all(sheet: &mut Sheet) {
    for case in &CASES {
        let mut lander = Lander::new(case);
        for step in 0..=STEPS {
            let (state, moment) = (lander.state(), format!("ms {step}"));
            let mut digest = Digest::default();
            state.iter().for_each(|(_, numbers)| digest.numbers(numbers));
            sheet.hash(case.name, &moment, digest);
            if step % 50 == 0 {
                state.iter().for_each(|(what, numbers)| sheet.numbers(case.name, &moment, what, numbers));
            }
            lander.step();
        }
        let strokes: Vec<String> = lander.legs.iter().map(|leg| format!("{:.3}/{:.3}/{:.3}", leg.main, leg.slid, -leg.anchor.z)).collect();
        println!("{} ({}): stroke, slide and depth of each pad {} m, speed left {:.1e} m/s", case.name, lander.soil.name, strokes.join(" "), lander.v.length());
    }
}
