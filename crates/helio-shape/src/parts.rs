//! Fittings that appear all over the site: flanges, valves, gauges, boxes, tanks.

use alloc::vec;
use alloc::vec::Vec;
use helio_math::{PI, clamp, cos, sin};

use crate::mesh::{MaterialId, Mesh, Skin};
use crate::sweep::{Section, hang, turn};
use crate::vec::{Dice, Place, UP, V3, length, scale, step, sub, unit};

/// Points of a domed end as a lathe profile, from `x` outward along the axis.
pub fn dome(x: f64, radius: f64, height: f64, steps: u32) -> Vec<(f64, f64)> {
    (0..=steps)
        .map(|i| {
            let a = f64::from(i) / f64::from(steps) * 0.5 * PI;
            (x + height * sin(a), if i == steps { 0.0 } else { radius * cos(a) })
        })
        .collect()
}

/// A closed vessel: a barrel from 0 to `length` with domes `bulge` high at both ends.
pub fn vessel(length: f64, radius: f64, bulge: f64, steps: u32) -> Vec<(f64, f64)> {
    let mut p: Vec<_> = dome(0.0, radius, bulge, steps).into_iter().rev().map(|(x, r)| (-x, r)).collect();
    p.extend(dome(length, radius, bulge, steps));
    p
}

impl Mesh {
    /// A pair of bolted flanges around a pipe, centered on `at`.
    pub fn flange(&mut self, at: V3, axis: V3, pipe: f64, skin: Skin) {
        let axis = unit(axis);
        let r = pipe * 1.35 + 0.03;
        let t = 0.012 + pipe * 0.12;
        let sides = if pipe > 0.05 { 24 } else { 14 };
        let disc = [(0.0, pipe * 0.9), (0.0, r), (t, r), (t, pipe * 0.9)];
        self.revolve(step(at, axis, -t - 0.002), axis, &disc, sides, skin);
        self.revolve(step(at, axis, 0.002), axis, &disc, sides, skin);
        self.revolve(step(at, axis, -0.002), axis, &[(0.0, r * 0.94), (0.004, r * 0.94)], sides, MaterialId::Rubber.of(skin.seed));
        let count = if pipe > 0.05 { 8 } else { 4 };
        let steel = MaterialId::BareSteel.of(skin.seed);
        let across = clamp(pipe * 0.3, 0.014, 0.04);
        self.bolt_circle(step(at, axis, t + 0.002), axis, (r + pipe) * 0.5 + 0.002, count, across, steel);
        self.bolt_circle(step(at, axis, -t - 0.002), scale(axis, -1.0), (r + pipe) * 0.5 + 0.002, count, across, steel);
    }

    /// Corrugated flexible joint between two points.
    pub fn bellows(&mut self, a: V3, b: V3, radius: f64, folds: u32, skin: Skin) {
        let axis = sub(b, a);
        let len = length(axis);
        let mut profile = vec![(0.0, radius * 0.98)];
        for i in 0..folds * 6 {
            let t = (f64::from(i) + 0.5) / f64::from(folds * 6);
            profile.push((t * len, radius * (1.09 - 0.09 * cos(t * f64::from(folds) * 2.0 * PI))));
        }
        profile.push((len, radius * 0.98));
        self.revolve(a, axis, &profile, 28, skin);
    }

    pub fn handwheel(&mut self, at: V3, axis: V3, radius: f64, skin: Skin) {
        self.ring(at, axis, radius, radius * 0.09, 24, 8, skin);
        let place = Place::along(at, axis);
        for i in 0..5 {
            let a = f64::from(i) / 5.0 * 2.0 * PI + f64::from(skin.seed % 10);
            self.rod(at, place.point([radius * cos(a), 0.0, radius * sin(a)]), radius * 0.055, 6, skin);
        }
        self.rod(step(at, place.y, -radius * 0.12), step(at, place.y, radius * 0.16), radius * 0.16, 12, skin);
    }

    /// A gate valve in a pipe along `axis`, its wheel out along `stem`.
    pub fn gate_valve(&mut self, at: V3, axis: V3, stem: V3, pipe: f64, body: Skin, wheel: Skin) {
        let axis = unit(axis);
        let stem = unit(stem);
        let r = pipe * 1.5;
        self.revolve(
            step(at, axis, -r * 1.2),
            axis,
            &[(0.0, pipe), (r * 0.4, pipe * 1.1), (r * 0.8, r), (r * 1.6, r), (r * 2.0, pipe * 1.1), (r * 2.4, pipe)],
            18,
            body,
        );
        for s in [-1.0, 1.0] {
            self.flange(step(at, axis, s * r * 1.45), axis, pipe, body);
        }
        self.revolve(
            at,
            stem,
            &[(0.0, r * 0.85), (r * 1.5, r * 0.8), (r * 1.5, r * 1.15), (r * 1.72, r * 1.15), (r * 1.72, r * 0.6), (r * 2.3, r * 0.35), (r * 2.3, 0.0)],
            16,
            body,
        );
        self.bolt_circle(step(at, stem, r * 1.72), stem, r * 0.95, 6, clamp(pipe * 0.3, 0.012, 0.035), MaterialId::BareSteel.of(body.seed));
        let top = r * 4.2;
        for s in [-1.0, 1.0] {
            let (foot, head) = (step(at, axis, s * r * 0.5), step(at, axis, s * r * 0.25));
            self.beam(step(foot, stem, r * 1.7), step(head, stem, top), Section::Tube(pipe * 0.25, pipe * 0.12), axis, body);
        }
        self.rod(step(at, stem, r * 2.2), step(at, stem, top + r * 0.8), pipe * 0.12, 8, MaterialId::BareSteel.of(body.seed));
        self.handwheel(step(at, stem, top), stem, r * 1.5, wheel);
    }

    /// A round valve body turned by a gas cylinder standing out along `stem`.
    pub fn main_valve(&mut self, at: V3, axis: V3, stem: V3, pipe: f64, body: Skin) {
        let (axis, stem) = (unit(axis), unit(stem));
        let r = pipe * 1.7;
        let belly: Vec<_> = (0..=10)
            .map(|i| {
                let a = (f64::from(i) / 10.0 - 0.5) * 2.4;
                (r + r * sin(a) / sin(1.2), pipe + (r - pipe) * (cos(a) - cos(1.2)) / (1.0 - cos(1.2)))
            })
            .collect();
        self.revolve(step(at, axis, -r), axis, &belly, 28, body);
        for s in [-1.0, 1.0] {
            self.flange(step(at, axis, s * (r + 0.02)), axis, pipe, body);
        }
        let steel = MaterialId::BareSteel.of(body.seed + 1);
        self.revolve(step(at, stem, r * 0.8), stem, &[(0.0, r * 0.62), (r * 0.45, r * 0.62), (r * 0.45, r * 0.4), (r * 0.9, r * 0.4)], 20, body);
        self.revolve(
            step(at, stem, r * 1.7),
            stem,
            &[
                (0.0, 0.0),
                (0.0, r * 0.72),
                (r * 0.16, r * 0.72),
                (r * 0.16, r * 0.56),
                (r * 1.7, r * 0.56),
                (r * 1.7, r * 0.72),
                (r * 1.86, r * 0.72),
                (r * 1.86, r * 0.2),
                (r * 2.0, r * 0.2),
                (r * 2.0, 0.0),
            ],
            24,
            steel,
        );
        self.bolt_circle(step(at, stem, r * 3.56), stem, r * 0.62, 6, pipe * 0.22, steel);
    }

    /// A dial gauge facing `front`.
    pub fn gauge(&mut self, at: V3, front: V3, radius: f64, seed: u32) {
        let place = Place::facing(at, front, UP);
        let r = radius;
        self.revolve(
            step(at, place.z, -r * 0.55),
            place.z,
            &[(0.0, 0.0), (0.0, r * 0.95), (r * 0.55, r * 0.95), (r * 0.55, r * 1.08), (r * 0.7, r * 1.08), (r * 0.7, r * 0.93), (r * 0.6, r * 0.93)],
            24,
            MaterialId::BareSteel.of(seed),
        );
        // The face's uv runs from -1 to 1 so that the material can print a scale on it.
        let skin = MaterialId::GaugeFace.of(seed);
        let n = 24;
        let base = self.vertex(step(at, place.z, r * 0.05), place.z, [0.0, 0.0], skin);
        for i in 0..n {
            let a = f64::from(i) / f64::from(n) * 2.0 * PI;
            self.vertex(place.point([r * 0.94 * cos(a), r * 0.94 * sin(a), r * 0.05]), place.z, [cos(a), sin(a)], skin);
        }
        for i in 0..n {
            self.indices.extend([base, base + 1 + i, base + 1 + (i + 1) % n]);
        }
        let a = 3.9 - f64::from(seed % 100) * 0.03;
        let needle = |t: f64| place.point([t * r * cos(a), t * r * sin(a), r * 0.1]);
        self.beam(needle(-0.2), needle(0.7), Section::Tube(0.002, r * 0.07), place.z, MaterialId::RedPaint.of(seed));
    }

    /// An electrical box on a wall facing `front`, its cover held by corner screws.
    pub fn junction_box(&mut self, at: V3, front: V3, size: V3, skin: Skin) {
        let place = Place::facing(at, front, UP);
        let half = scale(size, 0.5);
        self.block(&place, half, skin);
        let lid = Place { at: place.point([0.0, 0.0, half[2] + 0.004]), ..place };
        self.block(&lid, [half[0] + 0.008, half[1] + 0.008, 0.004], skin);
        let steel = MaterialId::BareSteel.of(skin.seed);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.bolt(lid.point([x * (half[0] - 0.012), y * (half[1] - 0.012), 0.004]), place.z, 0.012, steel);
        }
        self.block(&Place { at: lid.point([half[0] + 0.01, 0.0, 0.0]), ..place }, [0.008, half[1] * 0.3, 0.012], steel);
    }

    /// A vertical compressed gas bottle standing at `at`.
    pub fn gas_bottle(&mut self, at: V3, axis: V3, radius: f64, height: f64, skin: Skin) {
        let axis = unit(axis);
        let shoulder = height - radius * 1.3;
        let mut p = vec![(0.0, 0.0), (0.0, radius * 0.92), (radius * 0.12, radius), (shoulder, radius)];
        p.extend((1..=6).map(|i| {
            let a = f64::from(i) / 6.0 * 0.5 * PI;
            (shoulder + radius * sin(a), radius * (0.28 + 0.72 * cos(a)))
        }));
        p.extend([(height, radius * 0.28), (height, 0.0)]);
        self.revolve(at, axis, &p, 20, skin);
        let top = step(at, axis, height);
        let brass = MaterialId::Copper.of(skin.seed);
        self.rod(top, step(top, axis, radius * 0.55), radius * 0.13, 8, brass);
        self.handwheel(step(top, axis, radius * 0.6), axis, radius * 0.3, brass);
    }

    /// Loose cables from `a` to `b`, tied together at both ends.
    pub fn harness(&mut self, a: V3, b: V3, sag: f64, count: u32, dice: &mut Dice) {
        for i in 0..count {
            let r = dice.between(0.003, 0.008);
            let mut near = |p: V3| p.map(|x| x + dice.between(-0.02, 0.02));
            let (p, q) = (near(a), near(b));
            let material = if i % 4 == 3 { MaterialId::Copper } else { MaterialId::Rubber };
            let droop = sag * dice.between(0.8, 1.35);
            self.tube(&hang(p, q, droop, 12), r, 5, material.of(dice.seed()));
        }
    }

    /// A coil of hose hanging on a wall at `at`, facing `front`.
    pub fn hose_coil(&mut self, at: V3, front: V3, radius: f64, turns: u32, skin: Skin) {
        let place = Place::facing(at, front, UP);
        let path: Vec<V3> = (0..=turns * 24)
            .map(|i| {
                let t = f64::from(i) / 24.0;
                let r = radius * (1.0 + 0.05 * sin(t * 2.7));
                place.point([r * cos(t * 2.0 * PI), r * sin(t * 2.0 * PI) * 1.12, 0.03 + 0.044 * (t % 4.0)])
            })
            .collect();
        self.tube(&path, 0.028, 8, skin);
        self.rod(place.point([0.0, radius * 0.95, 0.0]), place.point([0.0, radius * 0.95, 0.25]), 0.03, 8, MaterialId::RustySteel.of(skin.seed));
    }

    /// A foot plate with anchor bolts under a column.
    pub fn base_plate(&mut self, at: V3, half: f64, skin: Skin) {
        self.cuboid([at[0] - half, at[1], at[2] - half], [at[0] + half, at[1] + 0.03, at[2] + half], skin);
        let bolt = MaterialId::RustySteel.of(skin.seed);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = [at[0] + x * half * 0.78, at[1] + 0.03, at[2] + z * half * 0.78];
            self.bolt(p, UP, 0.05, bolt);
            self.rod(p, step(p, UP, 0.07), 0.013, 6, bolt);
        }
    }

    /// A U bolt over a pipe at `at` that runs along `axis`, held by a strip on the side `back`.
    pub fn clamp(&mut self, at: V3, axis: V3, back: V3, pipe: f64, skin: Skin) {
        let place = Place::facing(at, back, axis);
        let r = pipe + 0.006;
        let mut path = vec![place.point([-r, 0.0, r + 0.03])];
        path.extend((0..=8).map(|i| {
            let a = PI * f64::from(i) / 8.0;
            place.point([-r * cos(a), 0.0, -r * sin(a)])
        }));
        path.push(place.point([r, 0.0, r + 0.03]));
        self.tube(&path, 0.006, 5, skin);
        self.block(&Place { at: place.point([0.0, 0.0, r + 0.01]), ..place }, [r * 1.6 + 0.01, 0.018, 0.006], skin);
    }

    /// A scroll casing around `axis`: a tube that grows as it goes around, then leaves straight.
    /// Returns where the outlet ends and its direction.
    pub fn volute(&mut self, at: V3, axis: V3, radius: f64, outlet: f64, start: f64, skin: Skin) -> (V3, V3) {
        let place = Place::along(at, axis);
        self.sheet(48, 16, skin, |u, v| {
            let (a, b) = (start + u * 1.94 * PI, turn(v));
            let t = outlet * (0.35 + 0.65 * u);
            let r = radius + t * 0.6 + t * cos(b);
            place.point([r * cos(a), t * sin(b), -r * sin(a)])
        });
        let a = start + 1.94 * PI;
        let out = place.direction([-sin(a), 0.0, -cos(a)]);
        let r = radius + outlet * 0.6;
        let from = place.point([r * cos(a), 0.0, -r * sin(a)]);
        let end = step(from, out, outlet * 2.4);
        self.rod(from, end, outlet, 20, skin);
        (end, out)
    }
}
