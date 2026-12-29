//! The solid world as the graphics card holds it, and where its lights are.

use std::borrow::Cow;

use glam::{DVec3, Vec3};
use helio_render_plume::glow::black_body_color;
use helio_render_plume::table::PIECES;
use helio_shape::{EngineShape, LampSpec, Mesh, StandLayout, Vertex, build_scene};
use wgpu::*;

use crate::frame::{EmitterUniform, LampUniform, MAX_EMITTERS, MAX_LAMPS};
use crate::gpu::Gpu;

pub const VERTEX_LAYOUT: VertexBufferLayout = VertexBufferLayout {
    array_stride: size_of::<Vertex>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32x2, 4 => Float32],
};

/// How many shadow layers one piece of fire takes: the faces of a cube.
pub const CUBE_FACES: u32 = 6;

pub struct Scene {
    pub layout: StandLayout,
    pub engine: EngineShape,
    pub vertices: Buffer,
    pub indices: Buffer,
    pub index_count: u32,
    /// The leading indices that are worth drawing in what wet ground reflects.
    pub reflected_count: u32,
    /// Fixed places along the exhaust. Only their brightness changes.
    pub emitters: [EmitterUniform; MAX_EMITTERS],
    pub lamps: Vec<LampUniform>,
    /// Kept for passes that trace the solid world on the processor.
    pub mesh: Mesh,
}

impl Scene {
    /// `props` are solid parts that stand there besides, drawn like the stand, for checks. No light bounces off them.
    pub fn new(gpu: &Gpu, layout: StandLayout, engine: EngineShape, props: Option<&Mesh>) -> Scene {
        let (mesh, lamps) = build_scene(&layout, &engine);
        let mut drawn = Cow::Borrowed(&mesh);
        if let Some(props) = props {
            drawn.to_mut().append(props);
        }
        let vertex_bytes: Vec<u8> = drawn.vertices.iter().flat_map(vertex_bytes).collect();
        Scene {
            vertices: gpu.buffer_with("scene vertices", &vertex_bytes, BufferUsages::VERTEX),
            indices: gpu.buffer_with("scene indices", bytemuck::cast_slice(&drawn.indices), BufferUsages::INDEX),
            index_count: drawn.indices.len() as u32,
            reflected_count: mesh.reflected,
            emitters: place_emitters(&layout, &engine),
            lamps: lamps.iter().take(MAX_LAMPS).enumerate().map(|(i, l)| lamp(l, i as u32)).collect(),
            layout,
            engine,
            mesh,
        }
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        self.draw_first(pass, self.index_count);
    }

    /// Only the first `count` indices.
    pub fn draw_first(&self, pass: &mut RenderPass, count: u32) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..count, 0, 0..1);
    }
}

fn vertex_bytes(v: &Vertex) -> [u8; 44] {
    let mut out = [0; 44];
    let floats = v.position.iter().chain(&v.normal).chain(&v.uv);
    for (chunk, f) in out.as_chunks_mut::<4>().0.iter_mut().zip(floats) {
        chunk.copy_from_slice(&f.to_le_bytes());
    }
    out[32..36].copy_from_slice(&v.material.to_le_bytes());
    out[36..40].copy_from_slice(&v.seed.to_le_bytes());
    out[40..].copy_from_slice(&v.wire.to_le_bytes());
    out
}

/// Eight pieces down the free jet, then two where it strikes the deflector.
fn place_emitters(layout: &StandLayout, engine: &EngineShape) -> [EmitterUniform; MAX_EMITTERS] {
    let nozzle = v3(layout.nozzle_exit);
    let impact = v3(layout.impact);
    std::array::from_fn(|i| {
        let (position, radius) = if i < PIECES {
            (nozzle.lerp(impact, (i as f32 + 0.5) / PIECES as f32), engine.exit_radius as f32 * (0.9 + 0.1 * i as f32))
        } else {
            // Just off the plate, which slopes down toward the way out.
            (impact + Vec3::new(0.10, 0.10, 0.0) + Vec3::new(0.3, -0.3, 0.0) * (i - PIECES) as f32, 0.25)
        };
        EmitterUniform { position, radius, intensity: Vec3::ZERO, shadow: (i as u32 * CUBE_FACES) as f32 }
    })
}

fn lamp(l: &LampSpec, index: u32) -> LampUniform {
    let (position, target) = (v3(l.position), v3(l.target));
    let direction = (target - position).normalize();
    let half = l.half_angle as f32;
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(half * 2.2, 1.0, 0.3);
    LampUniform {
        position,
        cos_outer: half.cos(),
        direction,
        cos_inner: (half * 0.55).cos(),
        intensity: v3(black_body_color(l.kelvin)) * l.candela as f32,
        shadow: (MAX_EMITTERS as u32 * CUBE_FACES + index) as f32,
        view_proj: proj * glam::camera::rh::view::look_at_mat4(position, target, Vec3::Y),
    }
}

pub fn v3(a: [f64; 3]) -> Vec3 {
    DVec3::from_array(a).as_vec3()
}
