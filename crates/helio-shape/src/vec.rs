//! Small vectors, and places to put parts.

use helio_math::{cos, sin, sqrt};

pub type V3 = [f64; 3];

pub const UP: V3 = [0.0, 1.0, 0.0];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// `a` moved by `s` times `d`.
pub fn step(a: V3, d: V3, s: f64) -> V3 {
    [a[0] + d[0] * s, a[1] + d[1] * s, a[2] + d[2] * s]
}
pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    step(a, sub(b, a), t)
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: V3) -> f64 {
    sqrt(dot(a, a))
}
/// `a` at length 1, or `UP` if it has no direction.
pub fn unit(a: V3) -> V3 {
    let l = length(a);
    if l < 1e-12 { UP } else { scale(a, 1.0 / l) }
}

/// Two unit vectors at right angles to `axis` and to each other.
pub fn sides_of(axis: V3) -> (V3, V3) {
    let up = if axis[1] * axis[1] > 0.81 { [1.0, 0.0, 0.0] } else { UP };
    let side = unit(cross(up, axis));
    (side, cross(axis, side))
}

/// Where a part built around its own origin stands, and which way its axes point.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: V3,
    pub x: V3,
    pub y: V3,
    pub z: V3,
}

impl Place {
    pub fn new(at: V3) -> Place {
        Place { at, x: [1.0, 0.0, 0.0], y: UP, z: [0.0, 0.0, 1.0] }
    }

    /// Turned by `angle` about the vertical, from +z toward +x.
    pub fn turned(at: V3, angle: f64) -> Place {
        let (s, c) = (sin(angle), cos(angle));
        Place { at, x: [c, 0.0, -s], y: UP, z: [s, 0.0, c] }
    }

    /// The part's own +z faces `front`, and its +y stays as close to `up` as it can.
    pub fn facing(at: V3, front: V3, up: V3) -> Place {
        let z = unit(front);
        let up = if length(cross(up, z)) < 1e-6 { sides_of(z).1 } else { up };
        let x = unit(cross(up, z));
        Place { at, x, y: cross(z, x), z }
    }

    /// The part's own +y points along `axis`.
    pub fn along(at: V3, axis: V3) -> Place {
        let y = unit(axis);
        let (z, x) = sides_of(y);
        Place { at, x, y, z }
    }

    /// The same place with its axes `s` long, for a part stamped at another size.
    pub fn scaled(self, s: f64) -> Place {
        Place { x: scale(self.x, s), y: scale(self.y, s), z: scale(self.z, s), ..self }
    }

    pub fn direction(&self, d: V3) -> V3 {
        [0, 1, 2].map(|i| self.x[i] * d[0] + self.y[i] * d[1] + self.z[i] * d[2])
    }

    pub fn point(&self, p: V3) -> V3 {
        add(self.at, self.direction(p))
    }
}

/// A seeded sequence of numbers, the same on every machine.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0x1234_5678_9ABC_DEF1))
    }

    /// Evenly spread from 0 up to 1.
    pub fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.roll()
    }

    /// A whole number from 0 up to, not including, `n`.
    pub fn pick(&mut self, n: u32) -> u32 {
        ((self.roll() * f64::from(n)) as u32).min(n - 1)
    }

    pub fn seed(&mut self) -> u32 {
        self.pick(1 << 20)
    }
}

/// Smooth noise over the plane, 0 to 1, with a bump about every meter.
pub fn noise(x: f64, y: f64, seed: u64) -> f64 {
    let (ix, iy) = (helio_math::floor(x), helio_math::floor(y));
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - ix), ease(y - iy));
    let corner = |dx: i64, dy: i64| {
        let (a, b) = ((ix as i64 + dx) as u64, (iy as i64 + dy) as u64);
        Dice::new(a.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ b.wrapping_mul(0xA076_1D64_78BD_642F).rotate_left(17) ^ seed).roll()
    };
    let top = corner(0, 0) * (1.0 - u) + corner(1, 0) * u;
    let bottom = corner(0, 1) * (1.0 - u) + corner(1, 1) * u;
    top * (1.0 - v) + bottom * v
}

/// Several layers of `noise`, each half the size and height of the one before. 0 to 1.
pub fn rough(x: f64, y: f64, layers: u32, seed: u64) -> f64 {
    let (mut sum, mut total, mut f, mut a) = (0.0, 0.0, 1.0, 1.0);
    for i in 0..layers {
        sum += a * noise(x * f + f64::from(i) * 17.3, y * f - f64::from(i) * 9.1, seed + u64::from(i));
        total += a;
        f *= 2.03;
        a *= 0.5;
    }
    sum / total
}
