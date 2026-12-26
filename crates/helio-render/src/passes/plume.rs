//! The burning exhaust: its table, its light on everything else, and the pass that draws it.

use glam::Vec3;
use helio_packets::Plume;
use helio_render_plume::glow::Rgb;
use helio_render_plume::table::{ACROSS, ALONG, JetTable, LEVELS, PIECES, pressure_level};
use wgpu::*;

use super::gbuffer::GbufferImages;
use crate::frame::{EmitterUniform, FrameUniform};
use crate::gpu::{Bind, Gpu, HDR};

/// Mirrors `JET_TABLE_SCALE` in shaders/plume.wgsl.
const TABLE_SCALE: f32 = 1024.0;
/// Mirrors `TURNED_GLOW` in shaders/plume.wgsl.
const TURNED_GLOW: f32 = 2.6e5;

pub struct PlumePass {
    table: TextureView,
    pieces: Vec<[Rgb; PIECES]>,
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

impl PlumePass {
    /// `length` is the free distance between nozzle and deflector.
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, rated: &Plume, length: f64) -> PlumePass {
        let jet = JetTable::new(rated, length);
        let table = upload(gpu, &jet);
        let layout = gpu.layout("plume", ShaderStages::FRAGMENT, &[
            Bind::Depth(&gpu.target("any depth", [1, 1], crate::gpu::DEPTH), TextureViewDimension::D2),
            Bind::Tex(&table, TextureViewDimension::D3),
        ]);
        let over = BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add },
            alpha: BlendComponent::OVER,
        };
        let pipeline = gpu.fullscreen(&gpu.shader("plume_march"), "plume_fs", &[frame_layout, &layout], HDR, Some(over));
        PlumePass { table, pieces: jet.pieces, layout, pipeline }
    }

    pub fn group(&self, gpu: &Gpu, images: &GbufferImages) -> BindGroup {
        gpu.bind("plume", &self.layout, &[Bind::Depth(&images.depth, TextureViewDimension::D2), Bind::Tex(&self.table, TextureViewDimension::D3)])
    }

    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, target: &TextureView) {
        crate::gpu::draw_fullscreen(encoder, "plume", target, true, &self.pipeline, &[frame, group]);
    }

    /// Light the whole exhaust sends out from each emitter's place, so that the scene is lit by
    /// the same fire the camera sees.
    pub fn light(&self, frame: &FrameUniform, chamber: f32, emitters: &mut [EmitterUniform]) {
        let at = (pressure_level(f64::from(chamber)) * LEVELS as f64 - 0.5).clamp(0.0, LEVELS as f64 - 1.001);
        let (low, blend) = (at as usize, at.fract());
        let fade = (pressure_level(f64::from(chamber)) / 0.16).clamp(0.0, 1.0);
        for (i, e) in emitters.iter_mut().enumerate() {
            e.intensity = if i < PIECES {
                let mix = |k: usize| self.pieces[low][i][k] * (1.0 - blend) + self.pieces[low + 1][i][k] * blend;
                Vec3::new(mix(0) as f32, mix(1) as f32, mix(2) as f32) * fade as f32
            } else {
                turned_light(e.position - Vec3::new(frame.bucket_exit.x, 0.0, 0.0), i < PIECES + 2, chamber)
            };
        }
    }
}

/// Candela from a stretch of the turned exhaust: `turned_exhaust` in shaders/plume.wgsl summed over its
/// cross-section. `place` is measured from the bucket's opening.
fn turned_light(place: Vec3, in_bucket: bool, chamber: f32) -> Vec3 {
    let past = place.x.max(0.0);
    let along = if in_bucket { 1.4 + place.x * 0.5 } else { 2.12 + past };
    let stretch = if in_bucket { 1.2 } else { 1.9 };
    let thick = 0.20 + 0.10 * along + 0.05 * past;
    let wide = (0.38 + 0.24 * along).min(1.9);
    // The sheet's cross-section: a bell across its thickness, a flat top across its width.
    let area = thick * (std::f32::consts::PI / 1.2).sqrt() * wide * 1.81;
    let hot = (-past / 3.6).exp() * (0.80 - 0.035 * past).max(0.0);
    let tint = Vec3::new(1.95, 0.60, 0.03).lerp(Vec3::new(1.45, 0.88, 0.26), hot.clamp(0.0, 1.0));
    tint * (TURNED_GLOW * chamber * hot * (0.25 + 0.7 * hot) * 0.6 * area * stretch)
}

fn upload(gpu: &Gpu, jet: &JetTable) -> TextureView {
    let size = [ALONG as u32, ACROSS as u32, LEVELS as u32];
    let texture = gpu.texture("jet table", size, TextureDimension::D3, TextureFormat::Rgba16Float, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, 1);
    let half: Vec<u16> = jet.texels.iter()
        .flat_map(|t| [t[0] / TABLE_SCALE, t[1] / TABLE_SCALE, t[2] / TABLE_SCALE, t[3]])
        .map(half_float).collect();
    gpu.upload(&texture, 0, bytemuck::cast_slice(&half), size[0] * 8);
    texture.create_view(&Default::default())
}

/// Nearest 16-bit float at or below `v`, for values that are not negative.
fn half_float(v: f32) -> u16 {
    let bits = v.clamp(0.0, 65_504.0).to_bits();
    let exponent = (bits >> 23) as i32 - 112;
    if exponent >= 1 {
        ((exponent as u32) << 10 | (bits >> 13) & 0x3ff) as u16
    } else {
        (v * 16_777_216.0) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_hold_their_value() {
        for (v, bits) in [(0.0, 0), (1.0, 0x3c00), (0.5, 0x3800), (65_504.0, 0x7bff), (1e9, 0x7bff), (2.0f32.powi(-24), 1)] {
            assert_eq!(half_float(v), bits, "{v}");
        }
    }
}
