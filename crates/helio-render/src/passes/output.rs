//! From light to the screen.

use wgpu::*;

use crate::gpu::{Bind, DEPTH, Gpu, HDR, draw_fullscreen};

pub struct OutputPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
    frame_layout: BindGroupLayout,
}

fn binds<'a>(hdr: &'a TextureView, veil: &'a TextureView, depth: &'a TextureView, allowed: &'a TextureView) -> [Bind<'a>; 4] {
    use TextureViewDimension::D2;
    [Bind::Tex(hdr, D2), Bind::Tex(veil, D2), Bind::Depth(depth, D2), Bind::Tex(allowed, D2)]
}

impl OutputPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, format: TextureFormat) -> OutputPass {
        let (any, depth) = (gpu.target("any", [1, 1], HDR), gpu.target("any depth", [1, 1], DEPTH));
        let layout = gpu.layout("output", ShaderStages::FRAGMENT, &binds(&any, &any, &depth, &any));
        let pipeline = gpu.fullscreen(&gpu.shader("output"), "output_fs", &[frame_layout, &layout], format, None);
        OutputPass { layout, pipeline, frame_layout: frame_layout.clone() }
    }

    /// `allowed` says how much of its light each part of the picture keeps, and takes turns as `sources` does.
    pub fn groups(&self, gpu: &Gpu, sources: &[TextureView; 2], veil: &TextureView, depth: &TextureView, allowed: &[TextureView; 2]) -> [BindGroup; 2] {
        [0, 1].map(|i| gpu.bind("output", &self.layout, &binds(&sources[i], veil, depth, &allowed[i])))
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, target: &TextureView) {
        draw_fullscreen(encoder, "output", target, false, &self.pipeline, &[frame, group]);
    }

    /// How far hot air bends the lines of sight of the same picture, into an `Rg32Float` image.
    pub fn bend(&self, gpu: &Gpu, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, target: &TextureView) {
        let pipeline = gpu.fullscreen(&gpu.shader("output"), "bend_fs", &[&self.frame_layout, &self.layout], TextureFormat::Rg32Float, None);
        draw_fullscreen(encoder, "bend", target, false, &pipeline, &[frame, group]);
    }
}
