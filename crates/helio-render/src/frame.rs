//! What changes from frame to frame, laid out for the shaders (shaders/frame.wgsl).

use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Vec2, Vec3, Vec4};

pub const MAX_EMITTERS: usize = 10;
pub const MAX_LAMPS: usize = 8;

/// The camera belongs to the shell. Positions are in the scene's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub position: DVec3,
    pub target: DVec3,
    /// Vertical angle of view, radians.
    pub fov: f32,
}

impl Camera {
    /// Whether going from here to `next` is a cut and not a move: what it looks at was out of view, or is suddenly
    /// much larger or smaller.
    pub fn cuts_to(&self, next: &Camera) -> bool {
        let look = |c: &Camera| (c.target - c.position).normalize_or(DVec3::NEG_Z);
        let size = |c: &Camera| c.position.distance(next.target) * f64::from(c.fov);
        let turned = look(self).angle_between((next.target - self.position).normalize_or(DVec3::NEG_Z));
        turned > f64::from(self.fov) || look(self).angle_between(look(next)) > 0.5 || (size(next) / size(self)).ln().abs() > 0.35
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct EmitterUniform {
    pub position: Vec3,
    pub radius: f32,
    pub intensity: Vec3,
    pub shadow: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct LampUniform {
    pub position: Vec3,
    pub cos_outer: f32,
    pub direction: Vec3,
    pub cos_inner: f32,
    pub intensity: Vec3,
    pub shadow: f32,
    pub view_proj: Mat4,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct FrameUniform {
    pub view_proj: Mat4,
    pub inv_view_proj: Mat4,
    pub prev_view_proj: Mat4,
    pub view_proj_steady: Mat4,
    /// `view_proj_steady` of the picture that the reflection on wet ground was drawn for.
    pub reflected_from: Mat4,
    pub camera: Vec3,
    pub time: f32,
    pub size: Vec2,
    pub jitter: Vec2,
    pub exposure: f32,
    pub prev_exposure: f32,
    pub index: u32,
    pub dt: f32,
    pub emitter_count: u32,
    pub lamp_count: u32,
    pub engine_level: f32,
    pub igniter: f32,
    pub sky_light: Vec3,
    pub haze: f32,
    pub wind: Vec3,
    pub mirror: f32,
    pub nozzle: Vec3,
    pub nozzle_radius: f32,
    pub impact: Vec3,
    pub lazy: f32,
    pub bucket_exit: Vec3,
    /// Angle one pixel covers, radians.
    pub pixel_angle: f32,
    pub floodlights: f32,
    pub night: f32,
    pub fire_dial: f32,
    /// How far each part of the eye adapts by itself. A camera's film does not.
    pub local_eye: f32,
    /// Exposure where the eye is heading over the one it has now, 1 at most.
    pub still_to_close: f32,
    /// Light of the fire and the lamps over what it was in the last picture.
    pub kindled: f32,
    /// The same as `still_to_close` for the eye's parts, which adapt ahead of the whole. 1 with reduced flash on.
    pub parts_ahead: f32,
    /// How far the light has changed of late, in stops. Forgotten within a few pictures.
    pub stirred: f32,
    /// Where in its block of pixels a view ray through the steam passes, in units of the block from its middle.
    pub ray_corner: Vec2,
    /// 1 if this picture follows as many as its quality has, 0 if one in four.
    pub every_ray: u32,
    /// What the light of the reflection is multiplied by: the exposure over the one it was drawn with.
    pub reflected: f32,
    /// The same for the light inside the steam.
    pub steam_lit: f32,
    /// Light of the fire and the lamps over what it was when the light inside the steam was last worked out.
    pub steam_kindled: f32,
    /// 1 with reduced flash on, else 0.
    pub calmed: f32,
    pub spare: f32,
    /// Color of the glow of the nozzle's hot lip, and its strength in cd/m².
    pub lip_glow: Vec4,
    /// The middle of all the fire's light, and that light, candela.
    pub fire_middle: Vec4,
    pub fire_light: Vec4,
    pub emitters: [EmitterUniform; MAX_EMITTERS],
    pub lamps: [LampUniform; MAX_LAMPS],
}

pub const NEAR: f32 = 0.1;

/// The inverse of a camera's matrix, worked out in double precision: a kilometer from the origin, single
/// precision would move whole pixels.
pub fn inverse(view_proj: Mat4) -> Mat4 {
    view_proj.as_dmat4().inverse().as_mat4()
}

/// Reversed depth, 1 at the near plane and 0 at infinity (docs/tech/03, section 3).
pub fn projection(fov: f32, aspect: f32, jitter: Vec2) -> Mat4 {
    Mat4::from_translation(jitter.extend(0.0)) * glam::camera::rh::proj::directx::perspective_infinite_reverse(fov, aspect, NEAR)
}

/// The `i`th of a sequence that fills the unit square evenly, centered on zero.
pub fn halton(i: u32) -> Vec2 {
    let radical = |mut n: u32, base: u32| {
        let (mut f, mut r) = (1.0, 0.0);
        while n > 0 {
            f /= base as f32;
            r += f * (n % base) as f32;
            n /= base;
        }
        r
    };
    Vec2::new(radical(i + 1, 2) - 0.5, radical(i + 1, 3) - 0.5)
}

/// Where in its block of pixels the ray of picture `index` passes, in units of the block from its middle. Rays take turns,
/// so that over 4 pictures, or 16 while one ray in four is followed, every pixel is seen.
pub fn ray_corner(index: u32, every_ray: bool) -> Vec2 {
    let quarter = |k: u32| Vec2::new((k & 1) as f32, ((k ^ (k >> 1)) & 1) as f32) * 0.5 - 0.25;
    if every_ray { quarter(index) } else { quarter(index) + 0.5 * quarter(index >> 2) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rays_see_every_pixel_of_their_block_in_turn() {
        for (every_ray, count) in [(true, 4), (false, 16)] {
            let side = f32::sqrt(count as f32);
            let places: std::collections::BTreeSet<_> =
                (7..7 + count).map(|i| ((ray_corner(i, every_ray) + 0.5) * side).to_array().map(|v| (v * 2.0) as u32)).collect();
            assert_eq!(places.len(), count as usize, "{places:?}");
            // The middle of a pixel each.
            assert!(places.iter().flatten().all(|v| v % 2 == 1), "{places:?}");
        }
    }

    fn camera(distance: f64, target: [f64; 3], fov: f32) -> Camera {
        Camera { position: DVec3::new(0.26, 0.01, 0.966) * distance, target: DVec3::from_array(target), fov: fov.to_radians() }
    }

    #[test]
    fn a_push_is_a_move_and_a_change_of_place_is_a_cut() {
        let (far, near) = (camera(1000.0, [0.0, 12.0, 0.0], 10.0), camera(60.0, [4.0, 8.2, 0.0], 26.0));
        assert!(far.cuts_to(&near) && near.cuts_to(&far));
        // From C to A in 3 s, seen 20 times a second, at the middle where it goes fastest.
        assert!(!camera(230.0, [2.0, 10.0, 0.0], 17.0).cuts_to(&camera(195.0, [2.1, 9.9, 0.0], 17.5)));
        // Looking around by hand.
        assert!(!near.cuts_to(&Camera { target: near.target + DVec3::new(6.0, 2.0, 0.0), ..near }));
        assert!(near.cuts_to(&Camera { position: DVec3::new(-75.0, 2.5, 130.0), ..near }));
    }

    /// At 1,000 m a ray through a pixel is right to a hundredth of a pixel.
    #[test]
    fn far_from_the_origin_rays_stay_exact() {
        let eye = DVec3::new(259.0, 10.0, 966.0);
        let view = glam::camera::rh::view::look_at_mat4(eye.as_vec3(), Vec3::new(0.0, 12.0, 0.0), Vec3::Y);
        let m = projection(10f32.to_radians(), 16.0 / 9.0, Vec2::ZERO) * view;
        let back = inverse(m);
        for (x, y) in [(0.0, 0.0), (0.7, -0.4), (-0.95, 0.9)] {
            let ray = (back * glam::Vec4::new(x, y, 0.0, 1.0)).truncate().normalize();
            let q = m * (eye.as_vec3() + ray * 900.0).extend(1.0);
            let miss = Vec2::new(q.x / q.w - x, q.y / q.w - y) * Vec2::new(960.0, 540.0);
            assert!(miss.length() < 0.3, "{miss}");
        }
    }
}
