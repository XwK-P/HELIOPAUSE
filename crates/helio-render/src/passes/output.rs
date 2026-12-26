//! From light to the screen.

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};

pub struct OutputPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

fn binds<'a>(hdr: &'a TextureView, veil: &'a TextureView) -> [Bind<'a>; 2] {
    [Bind::Tex(hdr, TextureViewDimension::D2), Bind::Tex(veil, TextureViewDimension::D2)]
}

impl OutputPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, format: TextureFormat) -> OutputPass {
        let any = gpu.target("any", [1, 1], HDR);
        let layout = gpu.layout("output", ShaderStages::FRAGMENT, &binds(&any, &any));
        let pipeline = gpu.fullscreen(&gpu.shader("output"), "output_fs", &[frame_layout, &layout], format, None);
        OutputPass { layout, pipeline }
    }

    pub fn groups(&self, gpu: &Gpu, sources: &[TextureView; 2], veil: &TextureView) -> [BindGroup; 2] {
        [0, 1].map(|i| gpu.bind("output", &self.layout, &binds(&sources[i], veil)))
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, target: &TextureView) {
        draw_fullscreen(encoder, "output", target, false, &self.pipeline, &[frame, group]);
    }
}
