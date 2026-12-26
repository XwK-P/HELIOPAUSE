//! Where the cameras stand, and how they breathe.

use glam::DVec3;
use helio_shape::ground_height;

/// Where the picture is taken from. Meters in the scene's frame, y up, engine axis at x = z = 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: DVec3,
    pub target: DVec3,
    /// Vertical angle of view, radians.
    pub fov: f32,
}

impl Pose {
    /// Unit vector toward the right of the picture.
    pub fn right(&self) -> DVec3 {
        (self.target - self.position).cross(DVec3::Y).normalize_or(DVec3::X)
    }
}

pub struct Shot {
    pub name: &'static str,
    position: [f64; 3],
    target: [f64; 3],
    fov_degrees: f32,
    /// How far the camera wanders by itself, as a share of the usual.
    drift: f64,
}

const fn shot(name: &'static str, position: [f64; 3], target: [f64; 3], fov_degrees: f32) -> Shot {
    Shot { name, position, target, fov_degrees, drift: 1.0 }
}

/// In the order of the number keys, from 1. The first three are the direction's positions A, B and
/// C: a camera no person could hold, the bunker behind the stand, and the observation point.
/// Exhaust leaves the stand along +x, to the right in all of them.
pub const SHOTS: [Shot; 7] = [
    shot("A  60 m", [30.0, 2.2, 51.96], [7.0, 8.0, 0.0], 26.0),
    // Eyes close behind the slit, where a step to the side would show nothing but wall.
    Shot { drift: 0.01, ..shot("B  Bunker 150 m", [-75.0, 2.5, 130.0], [6.0, 9.0, 0.0], 15.0) },
    // Over the brow of its rise, so that the ground the fire lights is in sight.
    shot("C  1000 m", [258.8, 12.0, 965.9], [12.0, 38.0, 0.0], 10.0),
    shot("Stand", [-15.0, 1.7, 30.0], [2.5, 6.6, 0.0], 34.0),
    shot("Engine", [-4.5, 4.2, 9.0], [0.2, 5.0, 0.0], 38.0),
    shot("Wet ground", [-9.0, 0.32, 21.0], [2.5, 4.4, 0.0], 42.0),
    shot("Downstream", [34.0, 2.2, 14.0], [2.0, 6.0, 0.0], 36.0),
];
pub const CLOSE: usize = 0;
pub const BUNKER: usize = 1;
pub const OBSERVATION: usize = 2;

/// Inside the bunker the stand is seen through a slit and heard behind glass. The room reaches 5 m back from the
/// slit and as far to both sides (`buildings.rs` in helio-shape).
pub fn in_bunker(position: DVec3) -> bool {
    let eye = DVec3::from_array(SHOTS[BUNKER].position);
    let front = DVec3::new(-eye.x, 0.0, -eye.z).normalize();
    let from_eye = position - eye;
    (-5.5..0.5).contains(&from_eye.dot(front)) && from_eye.dot(front.cross(DVec3::Y)).abs() < 5.0 && from_eye.y < 0.9
}

impl Shot {
    pub fn pose(&self) -> Pose {
        Pose { position: DVec3::from_array(self.position), target: DVec3::from_array(self.target), fov: self.fov_degrees.to_radians() }
    }
}

/// What the player does with the camera in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Drag, in fractions of the picture's height, right and down.
    pub drag: [f32; 2],
    /// Wheel notches, positive to zoom in.
    pub zoom: f32,
    /// Right, up and forward, -1 to 1.
    pub walk: [f32; 3],
    pub fast: bool,
}

impl Input {
    fn is_idle(&self) -> bool {
        self.drag == [0.0; 2] && self.zoom == 0.0 && self.walk == [0.0; 3]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stance {
    /// One of `SHOTS`, and for how long.
    Shot(usize, f64),
    /// Wherever the player has gone.
    Free { position: DVec3, yaw: f64, pitch: f64, fov: f32 },
}

/// The operator behind the camera.
#[derive(Clone, Debug)]
pub struct Rig {
    /// Reduced motion: a camera on a tripod that stays where it is put.
    pub still: bool,
    stance: Stance,
    velocity: DVec3,
    time: f64,
}

impl Default for Rig {
    fn default() -> Rig {
        Rig { still: false, stance: Stance::Shot(0, 0.0), velocity: DVec3::ZERO, time: 0.0 }
    }
}

/// Over the ground, m.
const LOWEST: f64 = 0.25;
const FARTHEST: f64 = 1500.0;
const FOV_RANGE: (f32, f32) = (0.03, 1.4);

impl Rig {
    /// Cuts to a fixed shot, as between cameras in a film.
    pub fn choose(&mut self, shot: usize) {
        self.stance = Stance::Shot(shot.min(SHOTS.len() - 1), 0.0);
        self.velocity = DVec3::ZERO;
    }

    /// Carries on from wherever another camera has just been.
    pub fn take_over(&mut self, pose: Pose) {
        let (yaw, pitch) = angles(pose.target - pose.position);
        self.stance = Stance::Free { position: pose.position, yaw, pitch, fov: pose.fov };
        self.velocity = DVec3::ZERO;
    }

    /// The shot in use, unless the player has moved away from it.
    pub fn shot(&self) -> Option<usize> {
        match self.stance {
            Stance::Shot(i, _) => Some(i),
            Stance::Free { .. } => None,
        }
    }

    /// `noise` is how hard the engine shakes the air, 0 to 1.
    pub fn update(&mut self, input: &Input, noise: f32, dt: f32) -> Pose {
        let dt = f64::from(dt);
        self.time += dt;
        if let Stance::Shot(_, age) = &mut self.stance {
            *age += if self.still { 0.0 } else { dt };
        }
        if !input.is_idle() {
            self.move_freely(input, dt);
        }
        self.glide(input, dt);
        self.breathe(self.pose(), noise)
    }

    /// Where the camera is, without the movements of the hand.
    pub fn pose(&self) -> Pose {
        match self.stance {
            Stance::Shot(i, age) => drifting(&SHOTS[i], age),
            Stance::Free { position, yaw, pitch, fov } => Pose { position, target: position + direction(yaw, pitch) * 10.0, fov },
        }
    }

    fn move_freely(&mut self, input: &Input, dt: f64) {
        let pose = self.pose();
        let (mut yaw, mut pitch) = angles(pose.target - pose.position);
        // The scene follows the pointer.
        yaw -= f64::from(input.drag[0] * pose.fov);
        pitch = (pitch + f64::from(input.drag[1] * pose.fov)).clamp(-1.5, 1.5);
        let fov = (pose.fov * (-0.12 * input.zoom).exp()).clamp(FOV_RANGE.0, FOV_RANGE.1);
        self.stance = Stance::Free { position: pose.position, yaw, pitch, fov };

        let forward = direction(yaw, 0.0);
        let right = forward.cross(DVec3::Y);
        let [x, y, z] = input.walk.map(f64::from);
        // Farther from the engine there is more ground to cover.
        let speed = (pose.position.length() * 0.15).clamp(2.0, 60.0) * if input.fast { 4.0 } else { 1.0 };
        let wanted = (right * x + DVec3::Y * y + forward * z) * speed;
        self.velocity += (wanted - self.velocity) * (1.0 - (-dt / 0.15).exp());
    }

    fn glide(&mut self, input: &Input, dt: f64) {
        if input.walk == [0.0; 3] {
            self.velocity *= (-dt / 0.2).exp();
        }
        if let Stance::Free { position, .. } = &mut self.stance {
            *position = (*position + self.velocity * dt).clamp_length_max(FARTHEST);
            position.y = position.y.max(ground_height(position.x, position.z) + LOWEST);
        }
    }

    /// Small movements of a hand-held camera, and of one shaken by an engine.
    pub fn breathe(&self, pose: Pose, noise: f32) -> Pose {
        if self.still {
            return pose;
        }
        let t = self.time;
        let sway = |a: f64, b: f64| (1.07 * t + a).sin() + 0.55 * (2.31 * t + b).sin() + 0.25 * (4.73 * t + a - b).sin();
        let shake = |a: f64| (61.0 * t + a).sin() * (7.3 * t + 2.0 * a).sin();
        let reach = pose.target - pose.position;
        let near = (30.0 / pose.position.length().max(30.0)).powi(2) * f64::from(noise.clamp(0.0, 1.0));
        let size = f64::from(pose.fov) * reach.length();
        let right = reach.cross(DVec3::Y).normalize_or_zero();
        let hand = 0.0022 * size;
        let rumble = 0.0007 * size * near;
        let offset = right * (hand * sway(0.0, 1.3) + rumble * shake(0.4)) + DVec3::Y * (0.7 * hand * sway(2.1, 0.2) + rumble * shake(1.9));
        Pose { target: pose.target + offset, ..pose }
    }
}

/// A slow arc around the subject with a slight push, back and forth.
fn drifting(shot: &Shot, age: f64) -> Pose {
    let home = shot.pose();
    let target = home.target;
    let from = home.position - target;
    let swing = 0.035 * shot.drift * (age * std::f64::consts::TAU / 90.0).sin();
    let push = 1.0 - 0.035 * shot.drift * (0.5 - 0.5 * (age * std::f64::consts::TAU / 120.0).cos());
    let mut position = target + glam::DQuat::from_rotation_y(swing) * from * push;
    position.y = home.position.y;
    Pose { position, ..home }
}

fn direction(yaw: f64, pitch: f64) -> DVec3 {
    DVec3::new(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos())
}

fn angles(d: DVec3) -> (f64, f64) {
    let d = d.normalize_or(DVec3::NEG_Z);
    (d.x.atan2(-d.z), d.y.asin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_and_direction_agree() {
        for shot in &SHOTS {
            let d = (shot.pose().target - shot.pose().position).normalize();
            let (yaw, pitch) = angles(d);
            assert!((direction(yaw, pitch) - d).length() < 1e-12);
        }
    }

    #[test]
    fn taking_the_camera_does_not_jump() {
        let mut rig = Rig::default();
        rig.choose(3);
        let before = rig.update(&Input::default(), 0.0, 0.016);
        let after = rig.update(&Input { drag: [1e-6, 0.0], ..Input::default() }, 0.0, 0.0);
        let look = |p: &Pose| (p.target - p.position).normalize();
        assert!((before.position - after.position).length() < 1e-9);
        assert!((look(&before) - look(&after)).length() < 2e-3);
        assert_eq!(rig.shot(), None);
    }

    #[test]
    fn the_player_stays_above_ground_and_on_the_site() {
        for (shot, forward) in [(CLOSE, 1.0), (CLOSE, -1.0), (OBSERVATION, 1.0), (OBSERVATION, -1.0)] {
            let mut rig = Rig::default();
            rig.choose(shot);
            for _ in 0..2000 {
                let pose = rig.update(&Input { walk: [0.3, -1.0, forward], fast: true, ..Input::default() }, 1.0, 0.05);
                let ground = ground_height(pose.position.x, pose.position.z);
                assert!(pose.position.y >= ground + LOWEST - 1e-9 && pose.position.length() <= FARTHEST + 1.0);
            }
        }
    }

    #[test]
    fn drift_stays_near_the_chosen_place() {
        for shot in [CLOSE, BUNKER] {
            let mut rig = Rig::default();
            rig.choose(shot);
            let home = SHOTS[shot].pose().position;
            for _ in 0..4000 {
                let pose = rig.update(&Input::default(), 1.0, 0.05);
                assert!((pose.position - home).length() < 0.08 * home.length());
                assert_eq!(in_bunker(pose.position), shot == BUNKER);
            }
        }
    }

    #[test]
    fn the_bunker_camera_looks_through_its_slit() {
        let layout = helio_shape::StandLayout::default();
        assert_eq!(SHOTS[BUNKER].position, layout.bunker_eye);
        // Inner and outer face of the wall, 0.30 and 0.76 m before the eye, with a slit 0.61 by 0.10 m.
        let mut rig = Rig::default();
        rig.choose(BUNKER);
        for _ in 0..4000 {
            let eye = rig.update(&Input::default(), 1.0, 0.05).position - DVec3::from_array(layout.bunker_eye);
            let front = DVec3::new(-layout.bunker_eye[0], 0.0, -layout.bunker_eye[2]).normalize();
            assert!(eye.dot(front) < 0.25 && eye.dot(front.cross(DVec3::Y)).abs() < 0.12 && eye.y.abs() < 0.02, "{eye}");
        }
    }
}
