//! Lights the solid scene.

use wgpu::*;

use super::bounce::Bounce;
use super::gbuffer::GbufferImages;
use super::shadows::Shadows;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

pub struct LightingPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

fn binds<'a>(images: &'a GbufferImages, shadows: &'a Shadows, bounce: &'a Bounce, mirror: &'a TextureView) -> [Bind<'a>; 9] {
    use TextureViewDimension::{D2, D2Array, D3};
    [
        Bind::Tex(&images.albedo, D2),
        Bind::Tex(&images.shading, D2),
        Bind::Depth(&images.depth, D2),
        Bind::Depth(&shadows.maps, D2Array),
        Bind::SamplerCompare(&shadows.sampler),
        Bind::Tex(mirror, D2),
        Bind::Tex(&bounce.views[0], D3),
        Bind::Tex(&bounce.views[1], D3),
        Bind::Tex(&bounce.views[2], D3),
    ]
}

impl LightingPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, images: &GbufferImages, shadows: &Shadows, bounce: &Bounce, steam: &BindGroupLayout) -> LightingPass {
        let layout = gpu.layout("lighting", ShaderStages::FRAGMENT, &binds(images, shadows, bounce, &gpu.target("any", [1, 1], HDR)));
        let pipeline = gpu.fullscreen(&gpu.shader("lighting"), "lighting_fs", &[frame_layout, &layout, steam], HDR, None);
        LightingPass { layout, pipeline }
    }

    /// `mirror` is what wet ground reflects.
    pub fn group(&self, gpu: &Gpu, images: &GbufferImages, shadows: &Shadows, bounce: &Bounce, mirror: &TextureView) -> BindGroup {
        gpu.bind("lighting", &self.layout, &binds(images, shadows, bounce, mirror))
    }

    pub fn run(&self, work: &mut Work, frame: &BindGroup, group: &BindGroup, steam: &BindGroup, target: &TextureView) {
        draw_fullscreen(work, "lighting", target, false, &self.pipeline, &[frame, group, steam]);
    }
}
