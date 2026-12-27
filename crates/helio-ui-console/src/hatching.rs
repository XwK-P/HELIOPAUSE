//! Hatching at 45° inside a part of a ring, which is how a band looks on a gauge (docs/direction/30, section 2.1).

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use crate::geometry::Point;

/// The part of a ring from one direction clockwise to another.
#[derive(Clone, Copy, Debug)]
pub struct Sector {
    pub center: Point,
    pub inner: f64,
    pub outer: f64,
    pub from: f64,
    pub to: f64,
}

impl Sector {
    /// Lines that rise to the right, `apart` from each other. They stay where they are when the sector moves over them.
    pub fn hatched(&self, apart: f64) -> Vec<Vec<Point>> {
        let most = (self.outer / apart).floor() as i32;
        (-most..=most).flat_map(|n| self.within(f64::from(n) * apart)).collect()
    }

    /// The pieces inside of the line that passes the center at this distance.
    fn within(&self, distance: f64) -> Vec<Vec<Point>> {
        let foot = [self.center[0] + distance * FRAC_1_SQRT_2, self.center[1] + distance * FRAC_1_SQRT_2];
        let on = |along: f64| [foot[0] + along * FRAC_1_SQRT_2, foot[1] - along * FRAC_1_SQRT_2];
        let mut cuts: Vec<f64> = Vec::new();
        for radius in [self.inner, self.outer] {
            let half = (radius * radius - distance * distance).max(0.0).sqrt();
            cuts.extend([-half, half]);
        }
        for side in [self.from, self.to] {
            let (down, across) = side.sin_cos();
            // Where the line crosses the ray, or the ray's other half, which `holds` leaves out.
            if (across + down).abs() > f64::EPSILON {
                cuts.push(distance * (across - down) / (across + down));
            }
        }
        cuts.sort_by(f64::total_cmp);
        let pieces = cuts.windows(2).filter(|cut| cut[1] - cut[0] >= 1.0 && self.holds(on((cut[0] + cut[1]) / 2.0)));
        pieces.map(|cut| vec![on(cut[0]), on(cut[1])]).collect()
    }

    fn holds(&self, [x, y]: Point) -> bool {
        let [across, down] = [x - self.center[0], y - self.center[1]];
        let (distance, turn) = (across.hypot(down), (down.atan2(across) - self.from).rem_euclid(TAU));
        distance > self.inner && distance < self.outer && turn < self.to - self.from
    }
}
