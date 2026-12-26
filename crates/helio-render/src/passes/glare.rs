//! The veil of scattered light around bright things.

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

const SCALES: usize = 7;
/// From this scale on, light is counted before the picture's frames are averaged. That averaging steadies
/// edges by holding back specks of light, and a flame a kilometer away is no more than a speck.
const TRUE_FROM: usize = 3;

pub struct GlarePass {
    one: BindGroupLayout,
    two: BindGroupLayout,
    down: RenderPipeline,
    up: RenderPipeline,
    settle: RenderPipeline,
}

/// The same picture at half, quarter, ... size, going down and coming back up.
pub struct GlareImages {
    down: Vec<TextureView>,
    up: Vec<TextureView>,
    down_groups: Vec<BindGroup>,
    up_groups: Vec<BindGroup>,
    first: [BindGroup; 2],
    /// All the light in the newest frame, on its way to scale `TRUE_FROM`.
    newest: Vec<TextureView>,
    newest_groups: Vec<BindGroup>,
}

impl GlareImages {
    pub fn veil(&self) -> &TextureView {
        &self.up[0]
    }

    /// The picture without its glare, at a quarter of its size.
    pub fn quarter(&self) -> &TextureView {
        &self.down[1]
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
            settle: gpu.fullscreen(&module, "glare_settle_fs", &[frame_layout, &one], HDR, Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING)),
            one,
            two,
        }
    }

    /// `sources` are the two images the picture alternates between and `lit` the newest frame by itself.
    pub fn images(&self, gpu: &Gpu, size: [u32; 2], sources: &[TextureView; 2], lit: &TextureView) -> GlareImages {
        let make = |count: usize| -> Vec<TextureView> { (0..count).map(|i| gpu.target("glare", size.map(|s| s >> (i + 1)), HDR)).collect() };
        let (down, mut up) = (make(SCALES), make(SCALES - 1));
        up.push(down[SCALES - 1].clone());
        let single = |v: &TextureView| gpu.bind("glare", &self.one, &[Bind::Tex(v, TextureViewDimension::D2)]);
        let newest = make(TRUE_FROM);
        GlareImages {
            newest_groups: std::iter::once(lit).chain(&newest).map(single).collect(),
            newest,
            first: [single(&sources[0]), single(&sources[1])],
            down_groups: down[..SCALES - 1].iter().map(single).collect(),
            up_groups: (0..SCALES - 1)
                .map(|i| gpu.bind("glare", &self.two, &[Bind::Tex(&down[i], TextureViewDimension::D2), Bind::Tex(&up[i + 1], TextureViewDimension::D2)]))
                .collect(),
            down,
            up,
        }
    }

    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &GlareImages, turn: usize) {
        for (target, group) in images.newest.iter().zip(&images.newest_groups) {
            draw_fullscreen(work, "glare newest", target, false, &self.down, &[frame, group]);
        }
        for (i, target) in images.down.iter().enumerate() {
            if i == TRUE_FROM {
                draw_fullscreen(work, "glare settle", target, true, &self.settle, &[frame, &images.newest_groups[TRUE_FROM]]);
                continue;
            }
            let group = if i == 0 { &images.first[turn] } else { &images.down_groups[i - 1] };
            draw_fullscreen(work, "glare down", target, false, &self.down, &[frame, group]);
        }
        for i in (0..SCALES - 1).rev() {
            draw_fullscreen(work, "glare up", &images.up[i], false, &self.up, &[frame, &images.up_groups[i]]);
        }
    }
}
