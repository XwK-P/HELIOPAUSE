//! What the renderer draws besides the night engine's own stand (docs/tech/03, sections 2 and 3): parts whose shape follows from a
//! block, seen from anywhere and any way up. `stand/picture` builds it.

use glam::{DQuat, DVec3};
use helio_seen::{DefinitionHash, Pose};
use helio_shape::{LampSpec, Mesh};

use crate::frame::Camera;
use crate::gpu::Gpu;
use crate::{Exposure, Renderer};

/// An eye that may be turned any way, as it is about a part in a dark room, or about a craft in flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub position: DVec3,
    /// From an eye that looks along -z with y up.
    pub turn: DQuat,
    /// Vertical angle of view, radians.
    pub fov: f32,
}

impl From<Camera> for Eye {
    fn from(camera: Camera) -> Eye {
        let ahead = (camera.target - camera.position).normalize_or(DVec3::NEG_Z);
        Eye { position: camera.position, turn: glam::dcamera::rh::view::look_to_quat(ahead, DVec3::Y).inverse(), fov: camera.fov }
    }
}

/// Where a point falls in a picture of this size, in pixels from its upper left corner, by the same 32-bit numbers that the graphics
/// card gets. Nothing for a point behind the eye.
pub fn on_screen(eye: &Eye, size: [u32; 2], point: DVec3) -> Option<[f32; 2]> {
    let _ = (eye, size, point);
    unimplemented!("stand/picture")
}

/// Parts under lamps of their own in a black room, without ground, sky or air.
#[derive(Clone, Copy, Debug)]
pub struct Studio<'a> {
    pub parts: &'a [(Pose, &'a Mesh)],
    pub lamps: &'a [LampSpec],
    pub eye: Eye,
}

impl Studio<'_> {
    /// The light of each pixel, cd/m² in red, green and blue, row by row from the top.
    pub fn light(&self, gpu: &Gpu, size: [u32; 2]) -> Vec<[f32; 3]> {
        let _ = (gpu, size);
        unimplemented!("stand/picture")
    }
}

/// The tone curve by itself: what the screen sends out for each light that reaches the curve, both in linear Rec. 709. The light is
/// counted after exposure, so 0.18 is middle gray. What comes back lies between 0 and 1 and isn't rounded to the screen's steps.
pub fn film(gpu: &Gpu, light: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let _ = (gpu, light);
    unimplemented!("stand/picture")
}

/// The eye and the film without a scene, for light given by hand. It runs the passes that end every picture of the `Renderer`: the
/// glare, the meter, the eye's local part and the tone curve. So for the light that `Inside::averaged` holds of such a picture it
/// shows the same, save where hot air bends the view. White is what it is there, at a Site at night: lamplight of 3,400 K. Equal
/// parts of red, green and blue look blue.
pub struct Sight {
    pub exposure: Exposure,
    /// As that of the `Renderer`, but it counts with every `Exposure`, also with `Exposure::Fixed`. 0 makes a camera of the eye.
    pub local_eye: f32,
}

impl Sight {
    /// With the settings that a `Renderer` starts with.
    pub fn new(gpu: Gpu, size: [u32; 2]) -> Sight {
        let _ = (gpu, size);
        unimplemented!("stand/picture")
    }

    /// One more picture, `dt` seconds after the one before: of this light, in cd/m² of red, green and blue as Rec. 709 has them, row
    /// by row from the top. The eye goes by what it has measured, and that is every look before this one. So it knows a new light
    /// from the second look on. What comes back is what the screen sends out, as from `film`.
    pub fn look(&mut self, light: &[[f32; 3]], dt: f32) -> Vec<[f32; 3]> {
        let _ = (light, dt);
        unimplemented!("stand/picture")
    }

    /// As that of the `Renderer`.
    pub fn exposure_now(&self) -> f32 {
        unimplemented!("stand/picture")
    }
}

impl Renderer {
    /// What made the last picture, in the last `advance` and `draw`: the modules of `passes` that did work for it, each once, by
    /// name, such as `steam_light`, in the order in which they began. One whose work was kept from an earlier picture isn't among
    /// them, nor one that only works while the renderer is made.
    pub fn ran(&self) -> Vec<&'static str> {
        unimplemented!("stand/picture")
    }

    /// The shapes of blocks from the next picture on. Each unit of `Seen` is drawn with that of its block, in its place, and one
    /// whose block has no shape yet isn't drawn.
    pub fn shapes(&mut self, shapes: &[(DefinitionHash, &Mesh)]) {
        let _ = shapes;
        unimplemented!("stand/picture")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_eye_looks_where_its_camera_did() {
        let camera = Camera { position: DVec3::new(3.0, 2.0, -5.0), target: DVec3::new(-1.0, 4.0, 2.0), fov: 0.8 };
        let eye = Eye::from(camera);
        let ahead = (camera.target - camera.position).normalize();
        assert!((eye.turn * DVec3::NEG_Z).distance(ahead) < 1e-12);
        let up = eye.turn * DVec3::Y;
        assert!(up.y > 0.0 && (eye.turn * DVec3::X).y.abs() < 1e-12, "it stands upright: {up}");
    }
}
