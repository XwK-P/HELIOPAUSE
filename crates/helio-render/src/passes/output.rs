//! From light to the screen.

use wgpu::*;

use crate::gpu::{Bind, Gpu, draw_fullscreen};

pub struct OutputPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

impl OutputPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, hdr: &TextureView, format: TextureFormat) -> OutputPass {
        let layout = gpu.layout("output", ShaderStages::FRAGMENT, &[Bind::Tex(hdr, TextureViewDimension::D2)]);
        let pipeline = gpu.fullscreen(&gpu.shader("output"), "output_fs", &[frame_layout, &layout], format, None);
        OutputPass { layout, pipeline }
    }

    pub fn group(&self, gpu: &Gpu, hdr: &TextureView) -> BindGroup {
        gpu.bind("output", &self.layout, &[Bind::Tex(hdr, TextureViewDimension::D2)])
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, target: &TextureView) {
        draw_fullscreen(encoder, "output", target, false, &self.pipeline, &[frame, group]);
    }
}
