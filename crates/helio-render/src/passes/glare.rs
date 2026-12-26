//! The veil of scattered light around bright things.

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};

const SCALES: usize = 7;

pub struct GlarePass {
    one: BindGroupLayout,
    two: BindGroupLayout,
    down: RenderPipeline,
    up: RenderPipeline,
}

/// The same picture at half, quarter, ... size, going down and coming back up.
pub struct GlareImages {
    down: Vec<TextureView>,
    up: Vec<TextureView>,
    down_groups: Vec<BindGroup>,
    up_groups: Vec<BindGroup>,
    first: [BindGroup; 2],
}

impl GlareImages {
    pub fn veil(&self) -> &TextureView {
        &self.up[0]
    }
}

impl GlarePass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> GlarePass {
        let any = gpu.target("any", [1, 1], HDR);
        let bind = || Bind::Tex(&any, TextureViewDimension::D2);
        let one = gpu.layout("glare down", ShaderStages::FRAGMENT, &[bind()]);
        let two = gpu.layout("glare up", ShaderStages::FRAGMENT, &[bind(), bind()]);
        let module = gpu.shader("glare");
        GlarePass {
            down: gpu.fullscreen(&module, "glare_down_fs", &[frame_layout, &one], HDR, None),
            up: gpu.fullscreen(&module, "glare_up_fs", &[frame_layout, &two], HDR, None),
            one,
            two,
        }
    }

    /// `sources` are the two images the picture alternates between.
    pub fn images(&self, gpu: &Gpu, size: [u32; 2], sources: &[TextureView; 2]) -> GlareImages {
        let make = |count: usize| -> Vec<TextureView> {
            (0..count).map(|i| gpu.target("glare", size.map(|s| s >> (i + 1)), HDR)).collect()
        };
        let (down, mut up) = (make(SCALES), make(SCALES - 1));
        up.push(down[SCALES - 1].clone());
        let single = |v: &TextureView| gpu.bind("glare", &self.one, &[Bind::Tex(v, TextureViewDimension::D2)]);
        GlareImages {
            first: [single(&sources[0]), single(&sources[1])],
            down_groups: down[..SCALES - 1].iter().map(single).collect(),
            up_groups: (0..SCALES - 1).map(|i| {
                gpu.bind("glare", &self.two, &[Bind::Tex(&down[i], TextureViewDimension::D2), Bind::Tex(&up[i + 1], TextureViewDimension::D2)])
            }).collect(),
            down,
            up,
        }
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, images: &GlareImages, turn: usize) {
        for (i, target) in images.down.iter().enumerate() {
            let group = if i == 0 { &images.first[turn] } else { &images.down_groups[i - 1] };
            draw_fullscreen(encoder, "glare down", target, false, &self.down, &[frame, group]);
        }
        for i in (0..SCALES - 1).rev() {
            draw_fullscreen(encoder, "glare up", &images.up[i], false, &self.up, &[frame, &images.up_groups[i]]);
        }
    }
}
