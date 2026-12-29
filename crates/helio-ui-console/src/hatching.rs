//! Hatching at 45° inside a part of a ring, which is how a band looks on a gauge (docs/direction/30, section 2.1).

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use crate::geometry::{Point, toward};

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
    /// Lines at 45° to the direction of the sector's middle, `apart` from each other. The middle is halfway between two of them,
    /// so that a needle there covers neither. None runs along a side, so two cross even the narrowest sector if it is half as
    /// deep again as they are apart.
    pub fn hatched(&self, apart: f64) -> Vec<Vec<Point>> {
        let middle = (self.from + self.to) / 2.0;
        let slant = middle + FRAC_PI_4;
        let first = apart / 2.0 - (self.inner + self.outer) / 2.0 * FRAC_PI_4.sin();
        let count = |room: f64| (room / apart).floor() as i32;
        (-count(self.outer + first)..=count(self.outer - first)).flat_map(|n| self.within(slant, first + f64::from(n) * apart)).collect()
    }

    /// The pieces inside of a line with this slant that passes the center at this distance.
    fn within(&self, slant: f64, distance: f64) -> Vec<Vec<Point>> {
        let foot = toward(self.center, slant + FRAC_PI_2, distance);
        let on = |along: f64| toward(foot, slant, along);
        let mut cuts: Vec<f64> = Vec::new();
        for radius in [self.inner, self.outer] {
            let half = (radius * radius - distance * distance).max(0.0).sqrt();
            cuts.extend([-half, half]);
        }
        for side in [self.from, self.to] {
            let (down, across) = (slant - side).sin_cos();
            // Where the line crosses the ray, or the ray's other half, which `holds` leaves out.
            if down.abs() > f64::EPSILON {
                cuts.push(-distance * across / down);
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
