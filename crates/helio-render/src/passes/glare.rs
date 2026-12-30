//! The veil of scattered light around bright things.

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR};
use crate::profile::Work;

const SCALES: usize = 7;
/// From this scale on, light is counted before the picture's frames are averaged. That averaging steadies
/// edges by holding back specks of light, and a flame a kilometer away is no more than a speck.
const TRUE_FROM: usize = 3;

pub struct GlarePass {
    layout: BindGroupLayout,
    quarter: ComputePipeline,
    down: ComputePipeline,
    up: ComputePipeline,
    settle: ComputePipeline,
}

/// The same picture at half, quarter, ... size, going down and coming back up.
pub struct GlareImages {
    quarter: TextureView,
    veil: TextureView,
    /// What makes them, in order, for each of the two images the picture alternates between.
    steps: [Vec<Step>; 2],
}

#[derive(Clone, Copy)]
enum Kind {
    Quarter,
    Down,
    Settle,
    Up,
}

struct Step {
    kind: Kind,
    images: BindGroup,
    size: [u32; 2],
}

impl GlareImages {
    pub fn veil(&self) -> &TextureView {
        &self.veil
    }

    /// The picture without its glare, at a quarter of its size.
    pub fn quarter(&self) -> &TextureView {
        &self.quarter
    }
}

impl GlarePass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> GlarePass {
        let any = gpu.image("any", [1, 1], HDR);
        let layout = gpu.layout("glare", ShaderStages::COMPUTE, &binds([&any, &any], &any));
        let module = gpu.shader("glare");
        let pipeline = |entry| gpu.compute(&module, entry, &[frame_layout, &layout]);
        GlarePass { quarter: pipeline("glare_quarter"), down: pipeline("glare_down"), up: pipeline("glare_up"), settle: pipeline("glare_settle"), layout }
    }

    /// `sources` are the two images the picture alternates between and `lit` the newest frame by itself.
    pub fn images(&self, gpu: &Gpu, size: [u32; 2], sources: &[TextureView; 2], lit: &TextureView) -> GlareImages {
        let make = |count: usize| -> Vec<TextureView> { (0..count).map(|i| gpu.image("glare", size.map(|s| s >> (i + 1)), HDR)).collect() };
        let (down, up) = (make(SCALES), make(SCALES - 1));
        // All the light in the newest frame, on its way to scale `TRUE_FROM`. That scale remembers the last picture's.
        let [quarter, eighth] = [2, 3].map(|halvings: usize| gpu.image("glare", size.map(|s| s >> halvings), HDR));
        let settled = [down[TRUE_FROM].clone(), gpu.image("glare", size.map(|s| s >> (TRUE_FROM + 1)), HDR)];
        let step = |kind, from: [&TextureView; 2], to: &TextureView| Step {
            kind,
            images: gpu.bind("glare", &self.layout, &binds(from, to)),
            size: [to.texture().width(), to.texture().height()],
        };
        let halve = |from: &TextureView, to: &TextureView| step(Kind::Down, [from, from], to);
        let steps = [0, 1].map(|turn: usize| {
            let down = |i: usize| if i == TRUE_FROM { &settled[turn] } else { &down[i] };
            let counted = [step(Kind::Quarter, [lit, lit], &quarter), halve(&quarter, &eighth)];
            let going_down = (0..SCALES).map(|i| match i {
                0 => halve(&sources[turn], down(0)),
                TRUE_FROM => step(Kind::Settle, [&eighth, &settled[1 - turn]], down(i)),
                _ => halve(down(i - 1), down(i)),
            });
            let coming_up = (0..SCALES - 1).rev().map(|i| step(Kind::Up, [down(i), up.get(i + 1).unwrap_or(down(i + 1))], &up[i]));
            counted.into_iter().chain(going_down).chain(coming_up).collect()
        });
        GlareImages { quarter: down[1].clone(), veil: up[0].clone(), steps }
    }

    /// In a single pass, because on some cards a pass by itself takes longer than all that is done in it at the small scales.
    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &GlareImages, turn: usize) {
        let mut pass = work.compute("glare");
        pass.set_bind_group(0, frame, &[]);
        for step in &images.steps[turn] {
            pass.set_pipeline(match step.kind {
                Kind::Quarter => &self.quarter,
                Kind::Down => &self.down,
                Kind::Settle => &self.settle,
                Kind::Up => &self.up,
            });
            pass.set_bind_group(1, &step.images, &[]);
            pass.dispatch_workgroups(step.size[0].div_ceil(8), step.size[1].div_ceil(8), 1);
        }
    }
}

fn binds<'a>([from, other]: [&'a TextureView; 2], to: &'a TextureView) -> [Bind<'a>; 3] {
    let d2 = TextureViewDimension::D2;
    [Bind::Tex(from, d2), Bind::Tex(other, d2), Bind::StorageTex(to, HDR, d2)]
}
