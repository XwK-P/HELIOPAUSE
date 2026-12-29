//! Draws the steam and the lit air as seen from the camera, in two parts: in front of the fire and behind it.

use wgpu::*;

use super::gbuffer::GbufferImages;
use super::shadows::Shadows;
use super::steam::Steam;
use super::steam_light::SteamLight;
use crate::frame::Rays;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};
use crate::profile::Work;

/// Images whose size follows the window, and the groups that hold them.
pub struct SteamImages {
    size: [u32; 2],
    /// One for each of the four turns.
    march: [BindGroup; TURNS],
    air: [BindGroup; TURNS],
    share: BindGroup,
    gather: BindGroup,
    composite: BindGroup,
    /// From each pixel to where its steam was in the last frame, and how much of the pixel is steam.
    pub moved: TextureView,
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

/// The rays of a block of two by two take turns. Matches `ray_of_turn` in frame.wgsl.
const TURNS: usize = 4;
/// The view rays along each side of a block of which one looks closely at how much of the lit air lies in shadow.
/// Matches steam_air_share.wgsl.
fn share() -> u32 {
    if crate::tried("coarse") { 8 } else { 4 }
}

/// What the rays brought, with a layer for each of the four turns: the two parts, the distances they cover and how the
/// steam moves across the picture, then the two parts with the lit air in them.
struct Brought([Layers; 6]);

struct Layers {
    all: TextureView,
    each: [TextureView; TURNS],
}

impl Brought {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Brought {
        let size = [size[0].div_ceil(2), size[1].div_ceil(2), TURNS as u32];
        Brought(["steam front", "steam back", "steam span", "steam moved", "lit front", "lit back"].map(|label| {
            let image = gpu.texture(label, size, TextureDimension::D2, HDR, TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING, 1);
            let view = |dimension, first, count| {
                image.create_view(&TextureViewDescriptor {
                    dimension: Some(dimension),
                    base_array_layer: first,
                    array_layer_count: Some(count),
                    ..Default::default()
                })
            };
            Layers { all: view(TextureViewDimension::D2Array, 0, TURNS as u32), each: [0, 1, 2, 3].map(|turn| view(TextureViewDimension::D2, turn, 1)) }
        }))
    }
}

/// The whole picture put together from them: the two parts, the distances and the motion. Before them, the share of the
/// air's light that is not in shadow.
struct Whole {
    share: TextureView,
    parts: [TextureView; 4],
}

impl Whole {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Whole {
        Whole {
            share: gpu.target("air share", size.map(|n| n.div_ceil(share())), HDR),
            parts: ["whole front", "whole back", "whole span", "whole moved"].map(|label| gpu.target(label, size, HDR)),
        }
    }
}

impl SteamMarch {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamMarch {
        let effort = gpu.uniform("steam effort", &[0u32; 4]);
        let (rays, whole) = (Brought::new(gpu, [8, 8]), Whole::new(gpu, [8, 8]));
        let march_layout = gpu.layout("steam march", ShaderStages::COMPUTE, &march_binds(&effort, &rays, 0, images, shadows, steam, light));
        let share_layout = gpu.layout("steam air share", ShaderStages::COMPUTE, &share_binds(&effort, &rays, &whole, shadows));
        let air_layout = gpu.layout("steam air", ShaderStages::COMPUTE, &air_binds(&effort, &rays, 0, &whole));
        let gather_layout = gpu.layout("steam gather", ShaderStages::COMPUTE, &gather_binds(&effort, &rays, &whole, images));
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
        let efforts = [0, 1, 2, 3].map(|turn| gpu.uniform("steam effort", &[steam.quality.march_steps, scale, turn, 0]));
        let size = [images.depth.texture().width(), images.depth.texture().height()].map(|n| n.div_ceil(scale));
        let (rays, whole) = (Brought::new(gpu, size), Whole::new(gpu, size));
        let march = |turn: usize| gpu.bind("steam march", &self.march_layout, &march_binds(&efforts[turn], &rays, turn, images, shadows, steam, light));
        SteamImages {
            size,
            march: [0, 1, 2, 3].map(march),
            air: [0, 1, 2, 3].map(|turn| gpu.bind("steam air", &self.air_layout, &air_binds(&efforts[turn], &rays, turn, &whole))),
            share: gpu.bind("steam air share", &self.share_layout, &share_binds(&efforts[0], &rays, &whole, shadows)),
            gather: gpu.bind("steam gather", &self.gather_layout, &gather_binds(&efforts[0], &rays, &whole, images)),
            composite: gpu.bind("steam composite", &self.composite_layout, &composite_binds(&whole, images)),
            moved: whole.parts[3].clone(),
        }
    }

    pub fn run(&self, work: &mut Work, frame: &BindGroup, images: &SteamImages, light: &SteamLight, rays: &Rays, names: [&'static str; 4]) {
        let mut stage = |name: &'static str, pipeline: &ComputePipeline, groups: &[&BindGroup], block: u32| {
            {
                let mut pass = work.compute(name);
                pass.set_bind_group(0, frame, &[]);
                pass.set_bind_group(2, &light.read, &[]);
                pass.set_pipeline(pipeline);
                for group in groups {
                    pass.set_bind_group(1, *group, &[]);
                    pass.dispatch_workgroups(images.size[0].div_ceil(block), images.size[1].div_ceil(block), 1);
                }
            }
            work.mark(name);
        };
        let of = |groups: &'_ [BindGroup; TURNS]| rays.followed().map(|turn| groups[turn].clone()).collect::<Vec<_>>();
        stage(names[0], &self.march, &of(&images.march).iter().collect::<Vec<_>>(), 16);
        stage(names[1], &self.share, &[&images.share], 8 * share());
        stage(names[2], &self.air, &of(&images.air).iter().collect::<Vec<_>>(), 16);
        stage(names[3], &self.gather, &[&images.gather], 8);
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
    rays: &'a Brought,
    turn: usize,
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
        rays.write(0, turn),
        rays.write(1, turn),
        rays.write(2, turn),
        rays.write(3, turn),
        Bind::Uniform(effort),
        Bind::Tex(&f.inward, D3),
    ]
}

impl Brought {
    fn read(&self, image: usize) -> Bind<'_> {
        Bind::Tex(&self.0[image].all, TextureViewDimension::D2Array)
    }

    fn write(&self, image: usize, turn: usize) -> Bind<'_> {
        Bind::StorageTex(&self.0[image].each[turn], HDR, TextureViewDimension::D2)
    }
}

fn share_binds<'a>(effort: &'a Buffer, rays: &'a Brought, whole: &'a Whole, shadows: &'a Shadows) -> [Bind<'a>; 7] {
    let maps = Bind::Depth(&shadows.maps, TextureViewDimension::D2Array);
    let out = Bind::StorageTex(&whole.share, HDR, TextureViewDimension::D2);
    [rays.read(0), rays.read(1), rays.read(2), maps, Bind::SamplerCompare(&shadows.sampler), out, Bind::Uniform(effort)]
}

fn air_binds<'a>(effort: &'a Buffer, rays: &'a Brought, turn: usize, whole: &'a Whole) -> [Bind<'a>; 7] {
    let share = Bind::Tex(&whole.share, TextureViewDimension::D2);
    [rays.read(0), rays.read(1), rays.read(2), share, rays.write(4, turn), rays.write(5, turn), Bind::Uniform(effort)]
}

fn gather_binds<'a>(effort: &'a Buffer, rays: &'a Brought, whole: &'a Whole, images: &'a GbufferImages) -> [Bind<'a>; 10] {
    let d2 = TextureViewDimension::D2;
    let [front, back, span, moved] = whole.parts.each_ref().map(|part| Bind::StorageTex(part, HDR, d2));
    let depth = Bind::Depth(&images.depth, d2);
    [rays.read(4), rays.read(5), rays.read(2), rays.read(3), depth, Bind::Uniform(effort), front, back, span, moved]
}

fn composite_binds<'a>(whole: &'a Whole, images: &'a GbufferImages) -> [Bind<'a>; 4] {
    let d2 = TextureViewDimension::D2;
    let [front, back, span, _] = whole.parts.each_ref().map(|part| Bind::Tex(part, d2));
    [front, back, span, Bind::Depth(&images.depth, d2)]
}
