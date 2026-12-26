//! Slows sudden light on the screen for people whom it harms (game design, 8.7).

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

/// Cells of the grid that is laid over the picture.
const CELLS: [u32; 2] = [64, 36];

pub struct ReducedFlash {
    pub on: bool,
    layout: BindGroupLayout,
    limit: RenderPipeline,
    free: RenderPipeline,
}

/// Two grids that take turns as the last and the new one.
pub struct FlashImages {
    pub allowed: [TextureView; 2],
    groups: [BindGroup; 2],
}

fn binds<'a>(picture: &'a TextureView, veil: &'a TextureView, before: &'a TextureView) -> [Bind<'a>; 3] {
    [picture, veil, before].map(|v| Bind::Tex(v, TextureViewDimension::D2))
}

impl ReducedFlash {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> ReducedFlash {
        let any = gpu.target("any", [1, 1], HDR);
        let layout = gpu.layout("reduced flash", ShaderStages::FRAGMENT, &binds(&any, &any, &any));
        let module = gpu.shader("reduced_flash");
        let pipeline = |entry| gpu.fullscreen(&module, entry, &[frame_layout, &layout], HDR, None);
        ReducedFlash { on: false, limit: pipeline("limit_fs"), free: pipeline("free_fs"), layout }
    }

    /// `picture` is a small copy of the finished light and `veil` the glare over it.
    pub fn images(&self, gpu: &Gpu, picture: &TextureView, veil: &TextureView) -> FlashImages {
        let allowed = ["allowed a", "allowed b"].map(|label| gpu.target(label, CELLS, HDR));
        let groups = [1, 0].map(|old: usize| gpu.bind("reduced flash", &self.layout, &binds(picture, veil, &allowed[old])));
        FlashImages { allowed, groups }
    }

    /// Writes `images.allowed[turn]` from the other one.
    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &FlashImages, turn: usize) {
        let pipeline = if self.on { &self.limit } else { &self.free };
        draw_fullscreen(work, "reduced flash", &images.allowed[turn], false, pipeline, &[frame, &images.groups[turn]]);
    }
}
