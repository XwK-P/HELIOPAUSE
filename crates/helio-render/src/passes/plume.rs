//! The burning exhaust: its table, its light on everything else, and the pass that draws it.

use glam::Vec3;
use helio_packets::Plume;
use helio_render_plume::glow::Rgb;
use helio_render_plume::table::{ACROSS, ALONG, JetTable, LEVELS, PIECES, pressure_level};
use wgpu::*;

use super::gbuffer::GbufferImages;
use super::steam_march::Rays;
use crate::frame::{EmitterUniform, FrameUniform};
use crate::gpu::{Bind, Gpu, HDR, cover, half_float};
use crate::smoothstep;

/// Mirrors `JET_TABLE_SCALE` in shaders/plume.wgsl.
const TABLE_SCALE: f32 = 64.0;
/// The one dial for how bright the fire is, as a share of what the simulation expects, which is good to a
/// factor of three (PRP-M22). Direction: the flame's brightness belongs to the simulation.
pub const FIRE_DIAL: f32 = 1.0;
/// Lights that stand for the patch where the jet strikes the deflector.
pub const STRIKE_PIECES: usize = 2;

pub struct PlumePass {
    table: TextureView,
    pieces: Vec<[Rgb; PIECES]>,
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

impl PlumePass {
    /// `length` is the free distance between nozzle and deflector, and `steam` the layout of `Rays::around`.
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, steam: &BindGroupLayout, rated: &Plume, length: f64) -> PlumePass {
        let jet = JetTable::new(rated, length);
        let table = upload(gpu, &jet);
        let layout = gpu.layout(
            "plume",
            ShaderStages::FRAGMENT,
            &[Bind::Depth(&gpu.target("any depth", [1, 1], crate::gpu::DEPTH), TextureViewDimension::D2), Bind::Tex(&table, TextureViewDimension::D3)],
        );
        let over = BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::SrcAlpha, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        let pipeline = gpu.fullscreen(&gpu.shader("plume_march"), "fire_and_steam_fs", &[frame_layout, &layout, steam], HDR, Some(over));
        PlumePass { table, pieces: jet.pieces, layout, pipeline }
    }

    pub fn group(&self, gpu: &Gpu, images: &GbufferImages) -> BindGroup {
        gpu.bind("plume", &self.layout, &[Bind::Depth(&images.depth, TextureViewDimension::D2), Bind::Tex(&self.table, TextureViewDimension::D3)])
    }

    /// Lays the fire over the picture, and the steam behind it and before it.
    pub fn run(&self, pass: &mut RenderPass, frame: &BindGroup, group: &BindGroup, steam: &Rays) {
        cover(pass, &self.pipeline, &[frame, group, &steam.around]);
    }

    /// Light the whole exhaust sends out from each emitter's place, so that the scene is lit by
    /// the same fire the camera sees. `frame.fire_dial` counts for both.
    pub fn light(&self, frame: &FrameUniform, chamber: f32, emitters: &mut [EmitterUniform]) {
        let at = (pressure_level(f64::from(chamber)) * LEVELS as f64 - 0.5).clamp(0.0, LEVELS as f64 - 1.001);
        let (low, blend) = (at as usize, at.fract());
        let fade = jet_share(chamber);
        for (i, e) in emitters.iter_mut().enumerate() {
            e.intensity = if i < PIECES {
                let mix = |k: usize| self.pieces[low][i][k] * (1.0 - blend) + self.pieces[low + 1][i][k] * blend;
                let jet = Vec3::new(mix(0) as f32, mix(1) as f32, mix(2) as f32) * fade;
                jet * frame.fire_dial + small_light(frame, i)
            } else {
                strike_light(chamber) * frame.fire_dial / STRIKE_PIECES as f32
            };
        }
    }
}

/// How much of a jet there still is at this chamber pressure over rated. The same as `fade` in shaders/plume.wgsl.
fn jet_share(chamber: f32) -> f32 {
    smoothstep(0.0, 0.16, pressure_level(f64::from(chamber)) as f32)
}

/// Candela from the igniter's sparks and from fuel that burns at the lip after shutdown.
/// The first `LAZY_PIECES` lights below the nozzle share the leftover flame, which hangs about 2 m down.
fn small_light(frame: &FrameUniform, piece: usize) -> Vec3 {
    let sparks = if piece == 0 { 50.0 * frame.igniter } else { 0.0 };
    let lazy = if piece < LAZY_PIECES { LAZY_LIGHT * frame.fire_dial * frame.lazy / LAZY_PIECES as f32 } else { 0.0 };
    Vec3::new(2.0, 0.78, 0.13) * sparks + Vec3::new(2.2, 0.72, 0.05) * lazy
}
const LAZY_PIECES: usize = 3;
/// Leftover flame at its largest, cd (docs/simulation/missions/first-static-firing.md, start and shutdown).
const LAZY_LIGHT: f32 = 9700.0;

/// Candela from the patch where the jet strikes the deflector: `strike` in shaders/plume.wgsl summed up.
/// The jet no longer reaches the plate at speed below a fifth of rated pressure (light_strike_cd in
/// docs/simulation/reference/first-static-firing.csv).
fn strike_light(chamber: f32) -> Vec3 {
    Vec3::new(2.05, 0.74, 0.06) * (4400.0 * chamber * ((chamber - 0.14) / 0.06).clamp(0.0, 1.0))
}

fn upload(gpu: &Gpu, jet: &JetTable) -> TextureView {
    let size = [ALONG as u32, ACROSS as u32, LEVELS as u32];
    let texture = gpu.texture("jet table", size, TextureDimension::D3, TextureFormat::Rgba16Float, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, 1);
    let half: Vec<u16> = jet.texels.iter().flat_map(|t| [t[0] / TABLE_SCALE, t[1] / TABLE_SCALE, t[2] / TABLE_SCALE, t[3]]).map(half_float).collect();
    gpu.upload(&texture, 0, bytemuck::cast_slice(&half), size[0] * 8);
    texture.create_view(&Default::default())
}
