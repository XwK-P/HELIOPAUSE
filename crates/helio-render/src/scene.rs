//! The solid world as the graphics card holds it, and where its lights are.

use glam::{DVec3, Mat4, Vec3};
use helio_shape::{EngineShape, LampSpec, Mesh, StandLayout, Vertex, build_scene};
use wgpu::*;

use crate::frame::{EmitterUniform, LampUniform, MAX_EMITTERS, MAX_LAMPS};
use crate::gpu::Gpu;

pub const VERTEX_LAYOUT: VertexBufferLayout = VertexBufferLayout {
    array_stride: size_of::<Vertex>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32x2],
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
    pub fn new(gpu: &Gpu, layout: StandLayout, engine: EngineShape) -> Scene {
        let (mesh, lamps) = build_scene(&layout, &engine);
        let vertex_bytes: Vec<u8> = mesh.vertices.iter().flat_map(vertex_bytes).collect();
        Scene {
            vertices: gpu.buffer_with("scene vertices", &vertex_bytes, BufferUsages::VERTEX),
            indices: gpu.buffer_with("scene indices", bytemuck::cast_slice(&mesh.indices), BufferUsages::INDEX),
            index_count: mesh.indices.len() as u32,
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

fn vertex_bytes(v: &Vertex) -> [u8; 40] {
    let mut out = [0; 40];
    let floats = v.position.iter().chain(&v.normal).chain(&v.uv);
    for (chunk, f) in out.chunks_exact_mut(4).zip(floats) {
        chunk.copy_from_slice(&f.to_le_bytes());
    }
    out[32..36].copy_from_slice(&v.material.to_le_bytes());
    out[36..].copy_from_slice(&v.seed.to_le_bytes());
    out
}

/// Eight pieces down the free jet, two in the bucket, six along the turned exhaust.
fn place_emitters(layout: &StandLayout, engine: &EngineShape) -> [EmitterUniform; MAX_EMITTERS] {
    let nozzle = v3(layout.nozzle_exit);
    let impact = v3(layout.impact);
    let exit = v3(layout.bucket_exit);
    std::array::from_fn(|i| {
        let (position, radius) = match i {
            0..8 => (nozzle.lerp(impact, (i as f32 + 0.5) / 8.0), engine.exit_radius as f32 * (0.9 + 0.1 * i as f32)),
            8..10 => (impact.lerp(exit, 0.25 + 0.5 * (i - 8) as f32), 0.6),
            _ => {
                let t = (i - 10) as f32;
                (exit + Vec3::new(0.8 + 1.9 * t, 0.1 + 0.12 * t * t, 0.0), 0.8 + 0.15 * t)
            }
        };
        EmitterUniform { position, radius, intensity: Vec3::ZERO, shadow: (i as u32 * CUBE_FACES) as f32 }
    })
}

fn lamp(l: &LampSpec, index: u32) -> LampUniform {
    let (position, target) = (v3(l.position), v3(l.target));
    let direction = (target - position).normalize();
    let half = l.half_angle as f32;
    let proj = Mat4::perspective_infinite_reverse_rh(half * 2.2, 1.0, 0.3);
    LampUniform {
        position,
        cos_outer: half.cos(),
        direction,
        cos_inner: (half * 0.55).cos(),
        intensity: black_body(l.kelvin) * l.candela as f32,
        shadow: (MAX_EMITTERS as u32 * CUBE_FACES + index) as f32,
        view_proj: proj * Mat4::look_at_rh(position, target, Vec3::Y),
    }
}

/// Linear Rec. 709 color of a glowing body, with a luminance of 1.
pub fn black_body(kelvin: f64) -> Vec3 {
    let mut xyz = [0.0f64; 3];
    let lobe = |x: f64, mean: f64, s1: f64, s2: f64| {
        let t = (x - mean) / if x < mean { s1 } else { s2 };
        (-0.5 * t * t).exp()
    };
    // The eye's response as a sum of lobes (Wyman, Sloan and Shirley 2013).
    for nm in (380..=780).step_by(5) {
        let x = f64::from(nm);
        let meters = x * 1e-9;
        let power = 1.0 / (meters.powi(5) * ((0.014_387_77 / (meters * kelvin)).exp() - 1.0));
        xyz[0] += power * (1.056 * lobe(x, 599.8, 37.9, 31.0) + 0.362 * lobe(x, 442.0, 16.0, 26.7) - 0.065 * lobe(x, 501.1, 20.4, 26.2));
        xyz[1] += power * (0.821 * lobe(x, 568.8, 46.9, 40.5) + 0.286 * lobe(x, 530.9, 16.3, 31.1));
        xyz[2] += power * (1.217 * lobe(x, 437.0, 11.8, 36.0) + 0.681 * lobe(x, 459.0, 26.0, 13.8));
    }
    let [x, y, z] = xyz.map(|c| c / xyz[1]);
    Vec3::new(
        (3.2406 * x - 1.5372 * y - 0.4986 * z).max(0.0) as f32,
        (-0.9689 * x + 1.8758 * y + 0.0415 * z).max(0.0) as f32,
        (0.0557 * x - 0.2040 * y + 1.0570 * z).max(0.0) as f32,
    )
}

pub fn v3(a: [f64; 3]) -> Vec3 {
    DVec3::from_array(a).as_vec3()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hot_bodies_run_from_orange_to_white() {
        let (warm, white) = (black_body(2000.0), black_body(6500.0));
        assert!(warm.x > 2.0 * warm.y && warm.y > 4.0 * warm.z, "{warm}");
        assert!((white - Vec3::ONE).abs().max_element() < 0.08, "{white}");
    }
}
