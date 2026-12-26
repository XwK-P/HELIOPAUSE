//! Draws HELIOPAUSE's outside view (docs/tech/03).
//!
//! The renderer reads what the simulation shows (`helio-seen`) and never writes back.
//! It needs a wgpu device and a texture to draw into, and nothing of the engine around it, so the
//! same code runs inside the game's window, in a browser, and on a machine without a screen.

mod blue_noise;
pub mod frame;
pub mod gpu;
pub mod passes;
pub mod scene;
mod shaders;

use glam::{Vec2, Vec3};
use helio_packets::Plume;
use helio_seen::Seen;
use helio_shape::{EngineShape, StandLayout};
use wgpu::*;

pub use frame::Camera;
use frame::{FrameUniform, halton, projection};
use gpu::{Bind, Gpu, HDR};
use passes::gbuffer::{GbufferImages, GbufferPass};
use passes::lighting::LightingPass;
use passes::output::OutputPass;
use passes::plume::PlumePass;
use passes::shadows::Shadows;
use scene::{Scene, v3};

/// Settings that trade picture quality for speed. They never change what happens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    pub shadow_resolution: u32,
}

impl Quality {
    pub const MINIMUM: Quality = Quality { shadow_resolution: 512 };
    /// For checks on a machine without a graphics card.
    pub const CHECK: Quality = Quality { shadow_resolution: 256 };
}

/// What stands on the site and never changes.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub layout: StandLayout,
    pub engine: EngineShape,
    /// The engine's exhaust at rated chamber pressure.
    pub rated: Plume,
}

/// Images whose size follows the window.
struct Sized {
    size: [u32; 2],
    images: GbufferImages,
    lit: TextureView,
    lighting: BindGroup,
    plume: BindGroup,
    output: BindGroup,
}

pub struct Renderer {
    gpu: Gpu,
    scene: Scene,
    frame: FrameUniform,
    frame_buffer: Buffer,
    frame_group: BindGroup,
    shadows: Shadows,
    gbuffer: GbufferPass,
    lighting: LightingPass,
    plume: PlumePass,
    output: OutputPass,
    sized: Sized,
}

impl Renderer {
    /// Creates every pipeline and everything that depends only on the scene.
    pub fn new(gpu: Gpu, size: [u32; 2], output_format: TextureFormat, site: Site, quality: Quality) -> Renderer {
        let scene = Scene::new(&gpu, site.layout, site.engine);
        let fall = site.layout.nozzle_exit[1] - site.layout.impact[1];
        let frame = FrameUniform::default();
        let frame_buffer = gpu.uniform("frame", &frame);
        let (frame_layout, frame_group) = frame_binding(&gpu, &frame_buffer);

        let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("load") });
        let shadows = Shadows::new(&gpu, &mut encoder, &scene, quality.shadow_resolution);
        gpu.queue.submit([encoder.finish()]);

        let images = GbufferImages::new(&gpu, size);
        let lit = gpu.target("lit", size, HDR);
        let gbuffer = GbufferPass::new(&gpu, &frame_layout);
        let lighting = LightingPass::new(&gpu, &frame_layout, &images, &shadows);
        let output = OutputPass::new(&gpu, &frame_layout, &lit, output_format);
        let plume = PlumePass::new(&gpu, &frame_layout, &site.rated, fall);
        let sized = Sized {
            size,
            plume: plume.group(&gpu, &images),
            lighting: lighting.group(&gpu, &images, &shadows),
            output: output.group(&gpu, &lit),
            images,
            lit,
        };
        Renderer { gpu, scene, frame, frame_buffer, frame_group, shadows, gbuffer, lighting, plume, output, sized }
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size == self.sized.size {
            return;
        }
        let images = GbufferImages::new(&self.gpu, size);
        let lit = self.gpu.target("lit", size, HDR);
        self.sized = Sized {
            size,
            plume: self.plume.group(&self.gpu, &images),
            lighting: self.lighting.group(&self.gpu, &images, &self.shadows),
            output: self.output.group(&self.gpu, &lit),
            images,
            lit,
        };
    }

    /// Moves everything that drifts (steam, exposure) forward by `dt` seconds to the moment `seen` shows.
    pub fn advance(&mut self, seen: &Seen, dt: f32) {
        let f = &mut self.frame;
        f.time = seen.time.seconds() as f32;
        f.dt = dt;
        let engine = seen.engines.first().copied().unwrap_or_default();
        f.engine_level = engine.chamber as f32;
        f.igniter = engine.igniter as f32;
        f.bucket_exit = v3(self.scene.layout.bucket_exit);
        f.emitters = self.scene.emitters;
        let chamber = f.engine_level;
        let mut emitters = f.emitters;
        self.plume.light(f, chamber, &mut emitters);
        f.emitters = emitters;
        let total: f32 = f.emitters.iter().map(|e| e.intensity.dot(Vec3::new(0.2126, 0.7152, 0.0722))).sum();
        for (slot, lamp) in f.lamps.iter_mut().zip(&self.scene.lamps) {
            *slot = *lamp;
            slot.intensity *= seen.stand.floodlights as f32;
        }
        f.lamp_count = self.scene.lamps.len() as u32;
        f.emitter_count = if total > 0.0 { 16 } else { 0 };
        let lux = total / 900.0 + 60.0 * seen.stand.floodlights as f32 + 0.3;
        let target = 1.0 / (lux * 0.12);
        let settle = if f.exposure <= 0.0 { 1.0 } else if target < f.exposure { 1.0 - (-dt / 0.25).exp() } else { 1.0 - (-dt / 1.2).exp() };
        f.prev_exposure = f.exposure;
        f.exposure += (target - f.exposure) * settle;
    }

    /// Records one picture into `target`.
    pub fn draw(&mut self, encoder: &mut CommandEncoder, camera: &Camera, target: &TextureView) {
        self.update_frame(camera);
        let f = &self.frame_group;
        self.gbuffer.run(encoder, f, &self.scene, &self.sized.images);
        self.lighting.run(encoder, f, &self.sized.lighting, &self.sized.lit);
        self.plume.run(encoder, f, &self.sized.plume, &self.sized.lit);
        self.output.run(encoder, f, &self.sized.output, target);
    }

    fn update_frame(&mut self, camera: &Camera) {
        let f = &mut self.frame;
        let size = Vec2::new(self.sized.size[0] as f32, self.sized.size[1] as f32);
        let eye = camera.position.as_vec3();
        let view = glam::Mat4::look_at_rh(eye, camera.target.as_vec3(), Vec3::Y);
        let aspect = size.x / size.y;
        f.jitter = halton(f.index % 16) * 2.0 / size;
        f.prev_view_proj = f.view_proj_steady;
        f.view_proj_steady = projection(camera.fov, aspect, Vec2::ZERO) * view;
        f.view_proj = projection(camera.fov, aspect, f.jitter) * view;
        f.inv_view_proj = f.view_proj.inverse();
        f.camera = eye;
        f.size = size;
        f.index += 1;
        f.moon_direction = Vec3::new(-0.45, 0.55, -0.7).normalize();
        f.moon_light = Vec3::new(0.75, 0.85, 1.0) * 0.12;
        f.sky_light = Vec3::new(0.7, 0.85, 1.2) * 0.02;
        f.nozzle = v3(self.scene.layout.nozzle_exit);
        f.nozzle_radius = self.scene.engine.exit_radius as f32;
        f.impact = v3(self.scene.layout.impact);
        let exposed = FrameUniform { exposure: f.exposure * camera.exposure_bias.exp2(), ..*f };
        self.gpu.queue.write_buffer(&self.frame_buffer, 0, bytemuck::bytes_of(&exposed));
    }
}

/// Group 0 of every pass: the frame, three samplers and the noise tile.
fn frame_binding(gpu: &Gpu, buffer: &Buffer) -> (BindGroupLayout, BindGroup) {
    let sampler = |filter, address| gpu.device.create_sampler(&SamplerDescriptor {
        mag_filter: filter, min_filter: filter,
        address_mode_u: address, address_mode_v: address, address_mode_w: address, ..Default::default()
    });
    let clamp = sampler(FilterMode::Linear, AddressMode::ClampToEdge);
    let repeat = sampler(FilterMode::Linear, AddressMode::Repeat);
    let nearest = sampler(FilterMode::Nearest, AddressMode::ClampToEdge);
    let n = blue_noise::SIZE as u32;
    let noise = gpu.texture("blue noise", [n, n, 1], TextureDimension::D2, TextureFormat::Rgba8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, 1);
    gpu.upload(&noise, 0, &blue_noise::rgba8(), n * 4);
    let noise = noise.create_view(&Default::default());
    let binds = [Bind::Uniform(buffer), Bind::Sampler(&clamp), Bind::Sampler(&repeat), Bind::Sampler(&nearest), Bind::Tex(&noise, TextureViewDimension::D2)];
    let layout = gpu.layout("frame", ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE, &binds);
    let group = gpu.bind("frame", &layout, &binds);
    (layout, group)
}
