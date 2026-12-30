//! Steelwork: bolts, gussets, gratings, railings, ladders and stairs.

use alloc::vec::Vec;
use helio_math::{PI, clamp, cos, floor, max, min, sin};

use crate::mesh::{MaterialId, Mesh, Skin};
use crate::sweep::Section;
use crate::vec::{Dice, Place, UP, V3, add, cross, length, mix, step, sub, unit};

impl Mesh {
    /// A bolt head standing on a surface, `across` wide: a hexagon up close, a square elsewhere,
    /// nothing where it could not be seen.
    pub fn bolt(&mut self, at: V3, axis: V3, across: f64, skin: Skin) {
        if !self.resolves(across) {
            return;
        }
        let sides = if self.resolves(0.25 * across) { 6 } else { 4 };
        let place = Place::along(at, axis);
        let turned = (at[0] + at[1] * 3.0 + at[2] * 7.0) * 40.0;
        let r = across * 0.5 / cos(PI / f64::from(sides));
        let ring = |y: f64| -> Vec<V3> {
            (0..sides)
                .map(|i| {
                    let a = turned + f64::from(i) / f64::from(sides) * 2.0 * PI;
                    place.point([r * cos(a), y, -r * sin(a)])
                })
                .collect()
        };
        let (low, high) = (ring(0.0), ring(across * 0.65));
        for i in 0..sides as usize {
            let j = (i + 1) % sides as usize;
            self.face(&[low[i], low[j], high[j], high[i]], skin);
        }
        self.face(&high, skin);
    }

    /// Bolts evenly around a circle, all pointing along `axis`.
    pub fn bolt_circle(&mut self, center: V3, axis: V3, radius: f64, count: u32, across: f64, skin: Skin) {
        let place = Place::along(center, axis);
        for i in 0..count {
            let a = f64::from(i) / f64::from(count) * 2.0 * PI;
            self.bolt(place.point([radius * cos(a), 0.0, radius * sin(a)]), axis, across, skin);
        }
    }

    /// A bolted plate where members meet, facing `front`. `size` is its width and height.
    pub fn gusset(&mut self, at: V3, front: V3, size: [f64; 2], skin: Skin) {
        let place = Place::facing(at, front, UP);
        let [w, h] = [size[0] * 0.5, size[1] * 0.5];
        let c = 0.3 * min(w, h);
        self.plate(&place, &[[c - w, -h], [w - c, -h], [w, c - h], [w, h - c], [w - c, h], [c - w, h], [-w, h - c], [-w, c - h]], 0.014, skin);
        let n = 2 + (h / 0.09) as i32;
        for i in 0..n {
            let y = -h + 2.0 * h * (f64::from(i) + 0.5) / f64::from(n);
            for x in [-0.62 * w, 0.62 * w] {
                self.bolt(place.point([x, y, 0.007]), place.z, 0.034, skin);
            }
        }
    }

    /// A lumpy weld bead between two points.
    pub fn weld(&mut self, a: V3, b: V3, size: f64, seed: u32) {
        let mut dice = Dice::new(u64::from(seed));
        let n = ((length(sub(b, a)) / 0.05) as u32).clamp(3, 60);
        let bumps: Vec<f64> = (0..=n).map(|_| dice.between(0.75, 1.2)).collect();
        let path: Vec<V3> = (0..=n).map(|i| mix(a, b, f64::from(i) / f64::from(n))).collect();
        self.taper(&path, |t| size * bumps[(t * f64::from(n)) as usize], 5, MaterialId::RustySteel.of(seed));
    }

    /// One panel of open floor: upright bars along its longer side, thin rods across, a frame.
    /// Bars and rods are blades without thickness, seen from both sides.
    /// `lo` and `hi` are corners in x and z, `y` is the walking surface.
    pub fn grating(&mut self, lo: [f64; 2], hi: [f64; 2], y: f64, pitch: f64, skin: Skin) {
        let along_x = hi[0] - lo[0] > hi[1] - lo[1];
        let (depth, half) = (0.032, 0.003);
        let (a0, a1, b0, b1) = if along_x { (lo[0], hi[0], lo[1], hi[1]) } else { (lo[1], hi[1], lo[0], hi[0]) };
        let p = |a: f64, b: f64, y: f64| if along_x { [a, y, b] } else { [b, y, a] };
        let n = ((b1 - b0) / pitch) as u32;
        for i in 0..=n {
            let b = b0 + half + (b1 - b0 - 2.0 * half) * f64::from(i) / f64::from(n);
            self.face(&[p(a0, b, y - depth), p(a1, b, y - depth), p(a1, b, y), p(a0, b, y)], skin);
            self.strip(p(a0, b - half, y), p(a1, b + half, y), skin);
        }
        let n = ((a1 - a0) / 0.12) as u32;
        for i in 0..=n {
            let a = a0 + half + (a1 - a0 - 2.0 * half) * f64::from(i) / f64::from(n);
            self.strip(p(a - half, b0, y - 0.001), p(a + half, b1, y - 0.001), skin);
            if i == 0 || i == n {
                self.face(&[p(a, b0, y - depth), p(a, b1, y - depth), p(a, b1, y), p(a, b0, y)], skin);
            }
        }
    }

    /// A level rectangle between two corners, facing up.
    fn strip(&mut self, lo: V3, hi: V3, skin: Skin) {
        self.face(&[[lo[0], lo[1], hi[2]], hi, [hi[0], lo[1], lo[2]], lo], skin);
    }

    /// Posts, two rails and a toe board along a path of level or sloping stretches.
    pub fn handrail(&mut self, path: &[V3], skin: Skin) {
        let lift = |p: V3, h: f64| [p[0], p[1] + h, p[2]];
        for w in path.windows(2) {
            let (a, b) = (w[0], w[1]);
            for h in [0.55, 1.07] {
                self.rod(lift(a, h), lift(b, h), 0.021, 8, skin);
            }
            let n = -floor(-length(sub(b, a)) / 1.4) as u32;
            for i in 0..=n {
                let p = mix(a, b, f64::from(i) / f64::from(n));
                self.rod(p, lift(p, 1.07), 0.021, 8, skin);
            }
            if (a[1] - b[1]).abs() < 1e-6 {
                self.beam(lift(a, 0.055), lift(b, 0.055), Section::Tube(0.10, 0.006), UP, skin);
            }
        }
    }

    /// Two rails with round rungs from `base` straight up. `front` is the climber's side.
    pub fn ladder(&mut self, base: V3, height: f64, front: V3, caged: bool, skin: Skin) {
        let place = Place::facing(base, front, UP);
        for x in [-0.2, 0.2] {
            self.beam(place.point([x, 0.0, 0.0]), place.point([x, height, 0.0]), Section::Tube(0.06, 0.012), place.z, skin);
        }
        let n = (height / 0.3) as u32;
        for i in 1..=n {
            let y = f64::from(i) * 0.3 - 0.1;
            self.rod(place.point([-0.2, y, 0.0]), place.point([0.2, y, 0.0]), 0.0095, 6, skin);
        }
        if !caged {
            return;
        }
        let hoop = |y: f64, a: f64| place.point([0.36 * sin(a), y, 0.34 - 0.36 * cos(a)]);
        let mut y = 2.2;
        while y <= height {
            let arc: Vec<V3> = (0..=10).map(|i| hoop(y, 0.62 + f64::from(i) / 10.0 * (2.0 * PI - 1.24))).collect();
            self.tube(&arc, 0.012, 5, skin);
            y += 0.9;
        }
        for i in 0..5 {
            let a = 1.1 + f64::from(i) * 0.25 * (2.0 * PI - 2.2);
            self.rod(hoop(2.2, a), hoop(y - 0.9, a), 0.009, 5, skin);
        }
    }

    /// A flight of open steps from the foot to the head of the stair, with rails on both sides.
    pub fn stairs(&mut self, foot: V3, head: V3, width: f64, skin: Skin, rail: Skin) {
        let run = unit([head[0] - foot[0], 0.0, head[2] - foot[2]]);
        let side = cross(UP, run);
        for s in [-0.5, 0.5] {
            let (a, b) = (step(foot, side, s * width), step(head, side, s * width));
            self.beam(a, b, Section::Tube(0.2, 0.012), UP, skin);
            self.handrail(&[a, b], rail);
        }
        let tread = MaterialId::Grating.of(skin.seed);
        let n = ((head[1] - foot[1]) / 0.2) as u32;
        for i in 1..n {
            let p = mix(foot, head, f64::from(i) / f64::from(n));
            let place = Place { at: p, x: side, y: UP, z: run };
            for k in 0..6 {
                let z = -0.11 + f64::from(k) * 0.044;
                let corner = |x: f64, y: f64, z: f64| place.point([x * width, y, z]);
                self.face(&[corner(-0.5, -0.013, z), corner(0.5, -0.013, z), corner(0.5, 0.013, z), corner(-0.5, 0.013, z)], tread);
                self.face(
                    &[corner(-0.5, 0.013, z + 0.003), corner(0.5, 0.013, z + 0.003), corner(0.5, 0.013, z - 0.003), corner(-0.5, 0.013, z - 0.003)],
                    tread,
                );
            }
            self.block(&Place { at: place.point([0.0, 0.0, -0.13]), ..place }, [width * 0.5, 0.016, 0.012], tread);
        }
    }

    /// A tray of two rails and rungs with a pile of cables lying in it, open toward `open`.
    pub fn cable_tray(&mut self, a: V3, b: V3, open: V3, width: f64, cables: u32, dice: &mut Dice) {
        let skin = MaterialId::Galvanized.of(dice.seed());
        let side = unit(cross(unit(sub(b, a)), open));
        let len = length(sub(b, a));
        for s in [-0.5, 0.5] {
            let o = step([0.0; 3], side, s * width);
            self.beam(add(a, o), add(b, o), Section::Tube(0.08, 0.004), open, skin);
        }
        let n = (len / 0.25) as u32;
        for i in 0..=n {
            let p = step(mix(a, b, f64::from(i) / f64::from(n)), open, -0.03);
            self.beam(step(p, side, -0.5 * width), step(p, side, 0.5 * width), Section::Tube(0.012, 0.025), open, skin);
        }
        for _ in 0..cables {
            let r = dice.between(0.006, 0.016);
            let x = dice.between(-0.42, 0.42) * width;
            let steps = max(len / 0.4, 2.0) as u32;
            let path: Vec<V3> = (0..=steps)
                .map(|i| {
                    let p = mix(a, b, f64::from(i) / f64::from(steps));
                    let across = clamp(x + dice.between(-0.02, 0.02), -0.46 * width, 0.46 * width);
                    step(step(p, side, across), open, -0.02 + r + dice.between(0.0, 0.03))
                })
                .collect();
            self.tube(&path, r, 6, MaterialId::Rubber.of(dice.seed()));
        }
    }
}
