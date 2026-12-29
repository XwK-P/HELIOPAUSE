//! Draws the steam and the lit air as seen from the camera, in two parts: in front of the fire and behind it.

use wgpu::*;

use super::gbuffer::GbufferImages;
use super::shadows::Shadows;
use super::steam::Steam;
use super::steam_light::SteamLight;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

/// Images whose size follows the window, and the groups that hold them.
pub struct SteamImages {
    size: [u32; 2],
    march: BindGroup,
    share: BindGroup,
    air: BindGroup,
    /// Two of each take turns as the last picture and the new one.
    gather: [BindGroup; 2],
    composite: [BindGroup; 2],
    whole: [Whole; 2],
}

impl SteamImages {
    /// From each pixel to where its steam was in the last frame, and how much of the pixel is steam.
    pub fn moved(&self) -> [&TextureView; 2] {
        self.whole.each_ref().map(|whole| &whole.0[3])
    }
}

pub struct SteamMarch {
    march_layout: BindGroupLayout,
    share_layout: BindGroupLayout,
    air_layout: BindGroupLayout,
    gather_layout: BindGroupLayout,
    composite_layout: BindGroupLayout,
    march: ComputePipeline,
    share: ComputePipeline,
    air: ComputePipeline,
    gather: ComputePipeline,
    back: RenderPipeline,
    front: RenderPipeline,
}

/// The view rays along each side of a block of which one looks closely at how much of the lit air lies in shadow.
/// Matches steam_air_share.wgsl.
const SHARE: u32 = 4;

/// What the rays of one picture bring: the two parts, the distances they cover, how the steam moves across the picture, the
/// lit air of the two parts, and the share of its light that is not in shadow.
struct Parts([TextureView; 7]);

impl Parts {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Parts {
        let few = size.map(|n| n.div_ceil(SHARE));
        let names = ["steam front", "steam back", "steam span", "steam moved", "air front", "air back", "air share"];
        Parts(names.map(|label| gpu.target(label, if label == "air share" { few } else { size }, HDR)))
    }
}

/// The whole picture put together from them and from the last: the two parts with their air, the distances and the motion.
struct Whole([TextureView; 4]);

impl Whole {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Whole {
        Whole(["whole front", "whole back", "whole span", "whole moved"].map(|label| gpu.target(label, size, HDR)))
    }
}

impl SteamMarch {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamMarch {
        let effort = gpu.uniform("steam effort", &[0u32; 4]);
        let (parts, whole) = (Parts::new(gpu, [8, 8]), Whole::new(gpu, [8, 8]));
        let march_layout = gpu.layout("steam march", ShaderStages::COMPUTE, &march_binds(&effort, &parts, images, shadows, steam, light));
        let share_layout = gpu.layout("steam air share", ShaderStages::COMPUTE, &share_binds(&parts, shadows));
        let air_layout = gpu.layout("steam air", ShaderStages::COMPUTE, &air_binds(&parts));
        let gather_layout = gpu.layout("steam gather", ShaderStages::COMPUTE, &gather_binds(&effort, &parts, [&whole, &whole], images));
        let composite_layout = gpu.layout("steam composite", ShaderStages::FRAGMENT, &composite_binds(&whole, images));
        let over = BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::SrcAlpha, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        let composite = gpu.shader("steam_composite");
        let draw = |entry| gpu.fullscreen(&composite, entry, &[frame_layout, &composite_layout], HDR, Some(over));
        SteamMarch {
            march: gpu.compute(&gpu.shader("steam_march"), "march", &[frame_layout, &march_layout, &light.read_layout]),
            share: gpu.compute(&gpu.shader("steam_air_share"), "share_air", &[frame_layout, &share_layout, &light.read_layout]),
            air: gpu.compute(&gpu.shader("steam_air_smooth"), "smooth_air", &[frame_layout, &air_layout, &light.read_layout]),
            gather: gpu.compute(&gpu.shader("steam_gather"), "gather", &[frame_layout, &gather_layout]),
            back: draw("composite_back_fs"),
            front: draw("composite_front_fs"),
            march_layout,
            share_layout,
            air_layout,
            gather_layout,
            composite_layout,
        }
    }

    /// `scale` is the pixels of the picture per view ray, along one side.
    pub fn images(&self, gpu: &Gpu, scale: u32, images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamImages {
        let effort = gpu.uniform("steam effort", &[steam.quality.march_steps, scale, 0, 0]);
        let size = [images.depth.texture().width(), images.depth.texture().height()].map(|n| n.div_ceil(scale));
        let parts = Parts::new(gpu, size);
        let whole = [Whole::new(gpu, size), Whole::new(gpu, size)];
        let gather = |turn: usize| gpu.bind("steam gather", &self.gather_layout, &gather_binds(&effort, &parts, [&whole[1 - turn], &whole[turn]], images));
        SteamImages {
            size,
            march: gpu.bind("steam march", &self.march_layout, &march_binds(&effort, &parts, images, shadows, steam, light)),
            share: gpu.bind("steam air share", &self.share_layout, &share_binds(&parts, shadows)),
            air: gpu.bind("steam air", &self.air_layout, &air_binds(&parts)),
            gather: [0, 1].map(gather),
            composite: whole.each_ref().map(|whole| gpu.bind("steam composite", &self.composite_layout, &composite_binds(whole, images))),
            whole,
        }
    }

    /// Follows every `step`th view ray along each side, and puts the picture `turn` together.
    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, light: &SteamLight, step: u32, turn: usize) {
        let mut pass = work.compute("steam march");
        let mut run = |pipeline, own, block: u32| {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, frame, &[]);
            pass.set_bind_group(1, own, &[]);
            pass.set_bind_group(2, &light.read, &[]);
            pass.dispatch_workgroups(images.size[0].div_ceil(block), images.size[1].div_ceil(block), 1);
        };
        run(&self.march, &images.march, 8 * step);
        run(&self.share, &images.share, 8 * SHARE);
        run(&self.air, &images.air, 8 * step);
        run(&self.gather, &images.gather[turn], 8);
    }

    /// Lays what is behind the fire over the solid scene. Draw the fire after this.
    pub fn composite_back(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, lit: &TextureView, turn: usize) {
        draw_fullscreen(work, "steam behind the fire", lit, true, &self.back, &[frame, &images.composite[turn]]);
    }

    /// Lays what is in front of the fire over everything.
    pub fn composite_front(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, lit: &TextureView, turn: usize) {
        draw_fullscreen(work, "steam in front of the fire", lit, true, &self.front, &[frame, &images.composite[turn]]);
    }
}

fn march_binds<'a>(
    effort: &'a Buffer,
    parts: &'a Parts,
    images: &'a GbufferImages,
    shadows: &'a Shadows,
    steam: &'a Steam,
    light: &'a SteamLight,
) -> [Bind<'a>; 17] {
    use TextureViewDimension::{D2, D2Array, D3};
    let f = &steam.fields;
    [
        Bind::Tex(&f.flow, D3),
        Bind::Tex(&f.cover, D3),
        Bind::Tex(&f.drift[0], D3),
        Bind::Tex(&f.drift[1], D3),
        Bind::Tex(&f.billows, D3),
        Bind::Tex(&light.glow, D3),
        Bind::Tex(&light.direct, D3),
        Bind::Tex(&light.toward, D3),
        Bind::Depth(&images.depth, D2),
        Bind::Depth(&shadows.maps, D2Array),
        Bind::SamplerCompare(&shadows.sampler),
        Bind::StorageTex(&parts.0[0], HDR, D2),
        Bind::StorageTex(&parts.0[1], HDR, D2),
        Bind::StorageTex(&parts.0[2], HDR, D2),
        Bind::StorageTex(&parts.0[3], HDR, D2),
        Bind::Uniform(effort),
        Bind::Tex(&f.inward, D3),
    ]
}

fn share_binds<'a>(parts: &'a Parts, shadows: &'a Shadows) -> [Bind<'a>; 6] {
    let d2 = TextureViewDimension::D2;
    let read = |i: usize| Bind::Tex(&parts.0[i], d2);
    let maps = Bind::Depth(&shadows.maps, TextureViewDimension::D2Array);
    [read(0), read(1), read(2), maps, Bind::SamplerCompare(&shadows.sampler), Bind::StorageTex(&parts.0[6], HDR, d2)]
}

fn air_binds(parts: &Parts) -> [Bind<'_>; 6] {
    let d2 = TextureViewDimension::D2;
    let read = |i: usize| Bind::Tex(&parts.0[i], d2);
    let write = |i: usize| Bind::StorageTex(&parts.0[i], HDR, d2);
    [read(0), read(1), read(2), read(6), write(4), write(5)]
}

/// `whole` is the last picture and the new one.
fn gather_binds<'a>(effort: &'a Buffer, parts: &'a Parts, whole: [&'a Whole; 2], images: &'a GbufferImages) -> [Bind<'a>; 16] {
    let d2 = TextureViewDimension::D2;
    let ray = |i: usize| Bind::Tex(&parts.0[i], d2);
    let old = |i: usize| Bind::Tex(&whole[0].0[i], d2);
    let new = |i: usize| Bind::StorageTex(&whole[1].0[i], HDR, d2);
    let (depth, effort) = (Bind::Depth(&images.depth, d2), Bind::Uniform(effort));
    [ray(0), ray(1), ray(2), ray(3), ray(4), ray(5), old(0), old(1), old(2), old(3), depth, new(0), new(1), new(2), new(3), effort]
}

fn composite_binds<'a>(whole: &'a Whole, images: &'a GbufferImages) -> [Bind<'a>; 4] {
    let d2 = TextureViewDimension::D2;
    let read = |i: usize| Bind::Tex(&whole.0[i], d2);
    [read(0), read(1), read(2), Bind::Depth(&images.depth, d2)]
}
