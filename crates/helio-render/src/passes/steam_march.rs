//! Draws the steam and the lit air as seen from the camera, in two parts: in front of the fire and behind it.

use wgpu::*;

use super::gbuffer::GbufferImages;
use super::shadows::Shadows;
use super::steam::{Steam, SteamQuality};
use super::steam_light::SteamLight;
use crate::gpu::{Bind, Gpu, HDR, draw_fullscreen};

/// Images whose size follows the window, and the groups that hold them.
pub struct SteamImages {
    size: [u32; 2],
    march: BindGroup,
    composite: BindGroup,
    /// From each pixel to where its steam was in the last frame, and how much of the pixel is steam.
    pub moved: TextureView,
}

pub struct SteamMarch {
    scale: u32,
    effort: Buffer,
    march_layout: BindGroupLayout,
    composite_layout: BindGroupLayout,
    march: ComputePipeline,
    back: RenderPipeline,
    front: RenderPipeline,
}

/// The two parts, the distances they cover, and how the steam moves across the picture.
struct Parts([TextureView; 4]);

impl Parts {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Parts {
        Parts(["steam front", "steam back", "steam span", "steam moved"].map(|label| gpu.target(label, size, HDR)))
    }
}

impl SteamMarch {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamMarch {
        let SteamQuality { march_steps, march_scale, .. } = steam.quality;
        let effort = gpu.uniform("steam effort", &[march_steps, march_scale, 0, 0]);
        let parts = Parts::new(gpu, [8, 8]);
        let march_layout = gpu.layout("steam march", ShaderStages::COMPUTE, &march_binds(&effort, &parts, images, shadows, steam, light));
        let composite_layout = gpu.layout("steam composite", ShaderStages::FRAGMENT, &composite_binds(&parts, images));
        let over = BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::SrcAlpha, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        let composite = gpu.shader("steam_composite");
        let draw = |entry| gpu.fullscreen(&composite, entry, &[frame_layout, &composite_layout], HDR, Some(over));
        SteamMarch {
            scale: march_scale,
            march: gpu.compute(&gpu.shader("steam_march"), "march", &[frame_layout, &march_layout, &light.read_layout]),
            back: draw("composite_back_fs"),
            front: draw("composite_front_fs"),
            effort,
            march_layout,
            composite_layout,
        }
    }

    pub fn images(&self, gpu: &Gpu, full: [u32; 2], images: &GbufferImages, shadows: &Shadows, steam: &Steam, light: &SteamLight) -> SteamImages {
        let size = full.map(|n| n.div_ceil(self.scale));
        let parts = Parts::new(gpu, size);
        SteamImages {
            size,
            march: gpu.bind("steam march", &self.march_layout, &march_binds(&self.effort, &parts, images, shadows, steam, light)),
            composite: gpu.bind("steam composite", &self.composite_layout, &composite_binds(&parts, images)),
            moved: parts.0[3].clone(),
        }
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, images: &SteamImages, light: &SteamLight) {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("steam march"), timestamp_writes: None });
        pass.set_pipeline(&self.march);
        for (slot, group) in [frame, &images.march, &light.read].into_iter().enumerate() {
            pass.set_bind_group(slot as u32, group, &[]);
        }
        pass.dispatch_workgroups(images.size[0].div_ceil(8), images.size[1].div_ceil(8), 1);
    }

    /// Lays what is behind the fire over the solid scene. Draw the fire after this.
    pub fn composite_back(&self, encoder: &mut CommandEncoder, frame: &BindGroup, images: &SteamImages, lit: &TextureView) {
        draw_fullscreen(encoder, "steam behind the fire", lit, true, &self.back, &[frame, &images.composite]);
    }

    /// Lays what is in front of the fire over everything.
    pub fn composite_front(&self, encoder: &mut CommandEncoder, frame: &BindGroup, images: &SteamImages, lit: &TextureView) {
        draw_fullscreen(encoder, "steam in front of the fire", lit, true, &self.front, &[frame, &images.composite]);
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

fn composite_binds<'a>(parts: &'a Parts, images: &'a GbufferImages) -> [Bind<'a>; 4] {
    let d2 = TextureViewDimension::D2;
    [Bind::Tex(&parts.0[0], d2), Bind::Tex(&parts.0[1], d2), Bind::Tex(&parts.0[2], d2), Bind::Depth(&images.depth, d2)]
}
