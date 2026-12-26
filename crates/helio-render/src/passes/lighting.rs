//! Lights the solid scene.

use wgpu::*;

use super::gbuffer::GbufferImages;
use super::shadows::Shadows;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};

pub struct LightingPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

fn binds<'a>(images: &'a GbufferImages, shadows: &'a Shadows, mirror: &'a TextureView) -> [Bind<'a>; 6] {
    use TextureViewDimension::{D2, D2Array};
    [
        Bind::Tex(&images.albedo, D2),
        Bind::Tex(&images.shading, D2),
        Bind::Depth(&images.depth, D2),
        Bind::Depth(&shadows.maps, D2Array),
        Bind::SamplerCompare(&shadows.sampler),
        Bind::Tex(mirror, D2),
    ]
}

impl LightingPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, images: &GbufferImages, shadows: &Shadows) -> LightingPass {
        let layout = gpu.layout("lighting", ShaderStages::FRAGMENT, &binds(images, shadows, &gpu.target("any", [1, 1], HDR)));
        let pipeline = gpu.fullscreen(&gpu.shader("lighting"), "lighting_fs", &[frame_layout, &layout], HDR, None);
        LightingPass { layout, pipeline }
    }

    /// `mirror` is what wet ground reflects.
    pub fn group(&self, gpu: &Gpu, images: &GbufferImages, shadows: &Shadows, mirror: &TextureView) -> BindGroup {
        gpu.bind("lighting", &self.layout, &binds(images, shadows, mirror))
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, target: &TextureView) {
        draw_fullscreen(encoder, "lighting", target, false, &self.pipeline, &[frame, group]);
    }
}
