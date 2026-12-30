//! Draws the solid scene's color, gloss, normals and depth.

use wgpu::*;

use crate::gpu::{DEPTH, Gpu, HDR};
use crate::profile::{Work, color};
use crate::scene::{Scene, VERTEX_LAYOUT};

/// The images one view of the solid scene fills.
pub struct GbufferImages {
    pub albedo: TextureView,
    pub shading: TextureView,
    pub depth: TextureView,
}

impl GbufferImages {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> GbufferImages {
        GbufferImages {
            albedo: gpu.target("albedo", size, TextureFormat::Rgba8Unorm),
            shading: gpu.target("shading", size, HDR),
            depth: gpu.target("depth", size, DEPTH),
        }
    }
}

pub struct GbufferPass {
    seen: RenderPipeline,
    /// The same from below the ground.
    mirrored: RenderPipeline,
}

impl GbufferPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> GbufferPass {
        let module = gpu.shader("gbuffer");
        let targets = [TextureFormat::Rgba8Unorm, HDR].map(|f| Some(f.into()));
        let pipeline =
            |entry| gpu.geometry(&module, "gbuffer_vs", Some(entry), &[frame_layout], &[Some(VERTEX_LAYOUT)], &targets, None, DepthBiasState::default());
        GbufferPass { seen: pipeline("gbuffer_fs"), mirrored: pipeline("gbuffer_mirrored_fs") }
    }

    /// Draws the scene, or as much of it as wet ground can reflect.
    pub fn run(&self, work: &mut Work, frame: &BindGroup, scene: &Scene, mirrored: bool, images: &GbufferImages) {
        let (pipeline, count) = if mirrored { (&self.mirrored, scene.reflected_count) } else { (&self.seen, scene.index_count) };
        let colors = [&images.albedo, &images.shading].map(|view| Some(color(view, LoadOp::Clear(Color::TRANSPARENT))));
        let depth_ops = Some(Operations { load: LoadOp::Clear(0.0), store: StoreOp::Store });
        let pipeline = if crate::attempt("DISCARD", 0.0) == 1.0 { &self.mirrored } else { pipeline };
        let mut pass = work.render("gbuffer", &colors, Some(RenderPassDepthStencilAttachment { view: &images.depth, depth_ops, stencil_ops: None }));
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, frame, &[]);
        scene.draw_first(&mut pass, count);
    }
}
