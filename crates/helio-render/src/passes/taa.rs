//! Averages frames, which removes jagged edges and the grain of every sampled light.

use wgpu::*;

use crate::frame::FrameUniform;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

pub struct TaaPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

/// Two images that take turns as the last result and the new one.
pub struct TaaImages {
    pub results: [TextureView; 2],
    /// For each turn, and then for a picture that follows few view rays through the steam and one that follows them all.
    groups: [[BindGroup; 2]; 2],
}

fn binds<'a>(lit: &'a TextureView, history: &'a TextureView, depth: &'a TextureView, steam: &'a TextureView) -> [Bind<'a>; 4] {
    use TextureViewDimension::D2;
    [Bind::Tex(lit, D2), Bind::Tex(history, D2), Bind::Depth(depth, D2), Bind::Tex(steam, D2)]
}

impl TaaPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> TaaPass {
        let (color, depth) = (gpu.target("any", [1, 1], HDR), gpu.target("any depth", [1, 1], crate::gpu::DEPTH));
        let layout = gpu.layout("taa", ShaderStages::FRAGMENT, &binds(&color, &color, &depth, &color));
        let pipeline = gpu.fullscreen(&gpu.shader("taa"), "taa_fs", &[frame_layout, &layout], HDR, None);
        TaaPass { layout, pipeline }
    }

    pub fn images(&self, gpu: &Gpu, size: [u32; 2], lit: &TextureView, depth: &TextureView, steam: [&TextureView; 2]) -> TaaImages {
        let results = [gpu.target("history a", size, HDR), gpu.target("history b", size, HDR)];
        let groups = [1, 0].map(|old| steam.map(|steam| gpu.bind("taa", &self.layout, &binds(lit, &results[old], depth, steam))));
        TaaImages { results, groups }
    }

    /// Writes `images.results[turn]` from the other one.
    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &TaaImages, now: &FrameUniform) {
        let turn = now.index as usize % 2;
        draw_fullscreen(work, "taa", &images.results[turn], false, &self.pipeline, &[frame, &images.groups[turn][now.every_ray as usize]]);
    }
}
