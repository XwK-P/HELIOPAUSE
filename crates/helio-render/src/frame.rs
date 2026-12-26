//! What changes from frame to frame, laid out for the shaders (shaders/frame.wgsl).

use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Vec2, Vec3};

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
    pub moon_direction: Vec3,
    pub wetness: f32,
    pub moon_light: Vec3,
    pub mirror: f32,
    pub wind: Vec3,
    pub deluge: f32,
    pub nozzle: Vec3,
    pub nozzle_radius: f32,
    pub impact: Vec3,
    pub lazy: f32,
    pub fog_color: Vec3,
    pub fire_dial: f32,
    pub bucket_exit: Vec3,
    /// Angle one pixel covers, radians.
    pub pixel_angle: f32,
    pub spare: Vec3,
    /// How far each part of the eye adapts by itself. A camera's film does not.
    pub local_eye: f32,
    pub emitters: [EmitterUniform; MAX_EMITTERS],
    pub lamps: [LampUniform; MAX_LAMPS],
}

pub const NEAR: f32 = 0.1;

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
