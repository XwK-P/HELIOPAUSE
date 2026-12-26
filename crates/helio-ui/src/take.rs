//! "Three seconds": one continuous take (direction for the night firing, 6.2). The story ends after
//! 24 seconds. The camera then holds until the test conductor's last line has been read.

use glam::DVec3;

use crate::camera::{CLOSE, OBSERVATION, Pose, SHOTS};

/// Black, while the picture settles, s.
pub const LEAD: f32 = 2.5;
pub const LENGTH: f32 = 28.5;
/// When the ignition command falls. The first flame follows a third of a second later.
pub const COMMAND: f32 = 3.0;
/// From the ignition command to the cutoff command, s.
pub const FIRING: f64 = 14.0;

const PUSH: (f32, f32) = (8.0, 11.0);
/// The close view tightens slowly until here.
const TIGHTENED: f32 = 17.0;
const CLOSE_FOV: (f32, f32) = (26.0, 18.0);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Take {
    /// Never leave the observation point: the light goes out and the roar keeps coming.
    pub stay: bool,
    /// Reduced motion: a short fade in place of the push.
    pub still: bool,
    /// Clip time, s. Negative while still black.
    pub time: f32,
}

impl Take {
    pub fn new(stay: bool, still: bool) -> Take {
        Take { stay, still, time: -LEAD }
    }

    pub fn is_over(&self) -> bool {
        self.time >= LENGTH
    }

    /// How black the picture is, 0 to 1.
    pub fn fade(&self) -> f32 {
        if self.time < 0.0 {
            return 1.0;
        }
        let opening = 1.0 - self.time / 0.6;
        let cut = (PUSH.0 + PUSH.1) / 2.0;
        let crossing = if self.still && !self.stay { 1.0 - (self.time - cut).abs() / 0.5 } else { 0.0 };
        opening.max(crossing).clamp(0.0, 1.0)
    }

    pub fn pose(&self) -> Pose {
        let (far, near) = (SHOTS[OBSERVATION].pose(), SHOTS[CLOSE].pose());
        if self.stay {
            return far;
        }
        let along = (self.time - PUSH.0) / (PUSH.1 - PUSH.0);
        let s = if self.still { f64::from(along > 0.5) } else { smooth(along) };
        let tighten = smooth((self.time - PUSH.1) / (TIGHTENED - PUSH.1)) as f32;
        let close_fov = (CLOSE_FOV.0 + (CLOSE_FOV.1 - CLOSE_FOV.0) * tighten).to_radians();
        Pose { position: between(far.position, near.position, s), target: approach(&far, &near, s), fov: far.fov * (close_fov / far.fov).powf(s as f32) }
    }
}

/// Starts and ends without a jerk.
fn smooth(x: f32) -> f64 {
    let x = f64::from(x.clamp(0.0, 1.0));
    x * x * x * (x * (6.0 * x - 15.0) + 10.0)
}

/// Closes the distance by equal factors in equal times, so the stand grows evenly.
fn between(far: DVec3, near: DVec3, s: f64) -> DVec3 {
    let flat = |p: DVec3| (p.x.hypot(p.z), p.z.atan2(p.x));
    let ((r0, a0), (r1, a1)) = (flat(far), flat(near));
    let r = r0 * (r1 / r0).powf(s);
    let a = a0 + (a1 - a0) * s;
    DVec3::new(r * a.cos(), far.y + (near.y - far.y) * s, r * a.sin())
}

/// The point looked at comes down from the sky above the stand as the camera nears it.
fn approach(far: &Pose, near: &Pose, s: f64) -> DVec3 {
    let left = (between(far.position, near.position, s).length() - near.position.length()) / (far.position.length() - near.position.length());
    near.target.lerp(far.target, left.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(time: f32) -> Pose {
        Take { time, ..Take::new(false, false) }.pose()
    }

    #[test]
    fn it_goes_from_c_to_a() {
        assert!((at(7.9).position.length() - 1000.0).abs() < 2.0);
        assert!((at(11.0).position - SHOTS[CLOSE].pose().position).length() < 0.01);
        assert!((at(11.0).fov.to_degrees() - 26.0).abs() < 0.1);
        assert!((at(18.0).fov.to_degrees() - 18.0).abs() < 0.1);
    }

    #[test]
    fn the_push_is_smooth() {
        let mut last = at(8.0);
        for i in 1..=180 {
            let next = at(8.0 + i as f32 / 60.0);
            assert!(next.position.length() <= last.position.length() + 1e-9);
            // Apparent size never jumps by more than a tenth from one frame to the next.
            assert!(last.position.length() / next.position.length() < 1.1);
            last = next;
        }
    }

    #[test]
    fn reduced_motion_never_moves() {
        for i in 0..200 {
            let take = Take { time: i as f32 * 0.1, ..Take::new(false, true) };
            let r = take.pose().position.length();
            assert!((r - 1000.0).abs() < 3.0 || (r - 60.0).abs() < 1.0);
            if (take.time - 9.5).abs() < 0.05 {
                assert!(take.fade() > 0.8);
            }
        }
    }
}
