//! Averages frames, which removes jagged edges and the grain of every sampled light.

use wgpu::*;

use crate::frame::FrameUniform;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

pub struct TaaPass {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
    cs: Option<(BindGroupLayout, ComputePipeline)>,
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
        let cs = (crate::attempt("TAA", 0.0) == 1.0).then(|| {
            let any = gpu.image("any", [1, 1], HDR);
            let mut b = Vec::from(binds(&color, &color, &depth, &color));
            b.push(Bind::StorageTex(&any, HDR, TextureViewDimension::D2));
            let layout = gpu.layout("taa cs", ShaderStages::COMPUTE, &b);
            let pipeline = gpu.compute(&gpu.shader("taa_cs"), "taa_cs", &[frame_layout, &layout]);
            (layout, pipeline)
        });
        TaaPass { layout, pipeline, cs }
    }

    pub fn images(&self, gpu: &Gpu, size: [u32; 2], lit: &TextureView, depth: &TextureView, steam: [&TextureView; 2]) -> TaaImages {
        if let Some((layout, _)) = &self.cs {
            let results = [gpu.image("history a", size, HDR), gpu.image("history b", size, HDR)];
            let groups = [0, 1].map(|new: usize| {
                steam.map(|steam| {
                    let mut b = Vec::from(binds(lit, &results[1 - new], depth, steam));
                    b.push(Bind::StorageTex(&results[new], HDR, TextureViewDimension::D2));
                    gpu.bind("taa cs", layout, &b)
                })
            });
            return TaaImages { results, groups };
        }
        let results = [gpu.target("history a", size, HDR), gpu.target("history b", size, HDR)];
        let groups = [1, 0].map(|old| steam.map(|steam| gpu.bind("taa", &self.layout, &binds(lit, &results[old], depth, steam))));
        TaaImages { results, groups }
    }

    /// Writes `images.results[turn]` from the other one.
    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &TaaImages, now: &FrameUniform) {
        let turn = now.index as usize % 2;
        if let Some((_, pipeline)) = &self.cs {
            let mut pass = work.compute("taa");
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, frame, &[]);
            pass.set_bind_group(1, &images.groups[turn][now.every_ray as usize], &[]);
            pass.dispatch_workgroups(images.results[0].texture().width().div_ceil(8), images.results[0].texture().height().div_ceil(8), 1);
            return;
        }
        draw_fullscreen(work, "taa", &images.results[turn], false, &self.pipeline, &[frame, &images.groups[turn][now.every_ray as usize]]);
    }
}
