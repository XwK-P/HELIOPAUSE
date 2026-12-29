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
    composite: BindGroup,
    /// From each pixel to where its steam was in the last frame, and how much of the pixel is steam.
    pub moved: TextureView,
}

pub struct SteamMarch {
    march_layout: BindGroupLayout,
    share_layout: BindGroupLayout,
    air_layout: BindGroupLayout,
    composite_layout: BindGroupLayout,
    march: ComputePipeline,
    share: ComputePipeline,
    air: ComputePipeline,
    back: RenderPipeline,
    front: RenderPipeline,
}

/// The view rays along each side of a block of which one looks closely at how much of the lit air lies in shadow.
/// Matches steam_air_share.wgsl.
const SHARE: u32 = 4;

/// The two parts, the distances they cover, how the steam moves across the picture, the lit air of the two parts, and the
/// share of its light that is not in shadow.
struct Parts([TextureView; 7]);

impl Parts {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Parts {
        let few = size.map(|n| n.div_ceil(SHARE));
        let names = ["steam front", "steam back", "steam span", "steam moved", "air front", "air back", "air share"];
        Parts(names.map(|label| gpu.target(label, if label == "air share" { few } else { size }, HDR)))
    }
}

impl SteamMarch {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamMarch {
        let effort = gpu.uniform("steam effort", &[0u32; 4]);
        let parts = Parts::new(gpu, [8, 8]);
        let march_layout = gpu.layout("steam march", ShaderStages::COMPUTE, &march_binds(&effort, &parts, images, shadows, steam, light));
        let share_layout = gpu.layout("steam air share", ShaderStages::COMPUTE, &share_binds(&parts, shadows));
        let air_layout = gpu.layout("steam air", ShaderStages::COMPUTE, &air_binds(&parts));
        let composite_layout = gpu.layout("steam composite", ShaderStages::FRAGMENT, &composite_binds(&parts, images));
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
            back: draw("composite_back_fs"),
            front: draw("composite_front_fs"),
            march_layout,
            share_layout,
            air_layout,
            composite_layout,
        }
    }

    /// `scale` is the pixels of the picture per view ray, along one side.
    pub fn images(&self, gpu: &Gpu, scale: u32, images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamImages {
        let effort = gpu.uniform("steam effort", &[steam.quality.march_steps, scale, 0, 0]);
        let size = [images.depth.texture().width(), images.depth.texture().height()].map(|n| n.div_ceil(scale));
        let parts = Parts::new(gpu, size);
        SteamImages {
            size,
            march: gpu.bind("steam march", &self.march_layout, &march_binds(&effort, &parts, images, shadows, steam, light)),
            share: gpu.bind("steam air share", &self.share_layout, &share_binds(&parts, shadows)),
            air: gpu.bind("steam air", &self.air_layout, &air_binds(&parts)),
            composite: gpu.bind("steam composite", &self.composite_layout, &composite_binds(&parts, images)),
            moved: parts.0[3].clone(),
        }
    }

    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, light: &SteamLight) {
        let mut pass = work.compute("steam march");
        let steps = [(&self.march, &images.march, 8), (&self.share, &images.share, 8 * SHARE), (&self.air, &images.air, 8)];
        for (pipeline, own, block) in steps {
            pass.set_pipeline(pipeline);
            for (slot, group) in [frame, own, &light.read].into_iter().enumerate() {
                pass.set_bind_group(slot as u32, group, &[]);
            }
            pass.dispatch_workgroups(images.size[0].div_ceil(block), images.size[1].div_ceil(block), 1);
        }
    }

    /// Lays what is behind the fire over the solid scene. Draw the fire after this.
    pub fn composite_back(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, lit: &TextureView) {
        draw_fullscreen(work, "steam behind the fire", lit, true, &self.back, &[frame, &images.composite]);
    }

    /// Lays what is in front of the fire over everything.
    pub fn composite_front(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, lit: &TextureView) {
        draw_fullscreen(work, "steam in front of the fire", lit, true, &self.front, &[frame, &images.composite]);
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

fn composite_binds<'a>(parts: &'a Parts, images: &'a GbufferImages) -> [Bind<'a>; 6] {
    let d2 = TextureViewDimension::D2;
    let read = |i: usize| Bind::Tex(&parts.0[i], d2);
    [read(0), read(1), read(2), Bind::Depth(&images.depth, d2), read(4), read(5)]
}
