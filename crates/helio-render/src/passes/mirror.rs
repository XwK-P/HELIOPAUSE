//! The scene as wet ground reflects it: drawn once more from below the ground, at half size.

use wgpu::*;

use super::bounce::Bounce;
use super::gbuffer::{GbufferImages, GbufferPass};
use super::lighting::LightingPass;
use super::plume::PlumePass;
use super::shadows::Shadows;
use crate::gpu::{Gpu, HDR};
use crate::scene::Scene;

pub struct Mirror {
    pub lit: TextureView,
    images: GbufferImages,
    lighting: BindGroup,
    plume: BindGroup,
}

impl Mirror {
    pub fn new(gpu: &Gpu, lighting: &LightingPass, plume: &PlumePass, shadows: &Shadows, bounce: &Bounce, size: [u32; 2]) -> Mirror {
        let images = GbufferImages::new(gpu, size);
        // A mirror shows no mirror.
        let nothing = gpu.target("no reflection", [1, 1], HDR);
        Mirror {
            lit: gpu.target("mirrored", size, HDR),
            lighting: lighting.group(gpu, &images, shadows, bounce, &nothing),
            plume: plume.group(gpu, &images),
            images,
        }
    }

    pub fn draw(&self, encoder: &mut CommandEncoder, frame: &BindGroup, gbuffer: &GbufferPass, lighting: &LightingPass, plume: &PlumePass, scene: &Scene) {
        gbuffer.run(encoder, frame, scene, &self.images);
        lighting.run(encoder, frame, &self.lighting, &self.lit);
        plume.run(encoder, frame, &self.plume, &self.lit);
    }
}
