//! Draws the solid scene's color, gloss, normals and depth.

use wgpu::*;

use crate::gpu::{DEPTH, Gpu, HDR};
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
    pipeline: RenderPipeline,
}

impl GbufferPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> GbufferPass {
        let module = gpu.shader("gbuffer");
        let targets = [TextureFormat::Rgba8Unorm, HDR].map(|f| Some(f.into()));
        let pipeline =
            gpu.geometry(&module, "gbuffer_vs", Some("gbuffer_fs"), &[frame_layout], &[Some(VERTEX_LAYOUT)], &targets, None, DepthBiasState::default());
        GbufferPass { pipeline }
    }

    /// Draws the first `count` indices of the scene.
    pub fn run(&self, encoder: &mut CommandEncoder, frame: &BindGroup, scene: &Scene, count: u32, images: &GbufferImages) {
        let color = |view| {
            Some(RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store },
            })
        };
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("gbuffer"),
            color_attachments: &[color(&images.albedo), color(&images.shading)],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &images.depth,
                depth_ops: Some(Operations { load: LoadOp::Clear(0.0), store: StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, frame, &[]);
        scene.draw_first(&mut pass, count);
    }
}
