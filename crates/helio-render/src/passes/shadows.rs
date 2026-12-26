//! What each light can see of the solid scene. The stand and its lights stand still,
//! so this is drawn once at load and only read afterwards.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use wgpu::*;

use crate::frame::{MAX_EMITTERS, MAX_LAMPS};
use crate::gpu::{Bind, DEPTH, Gpu};
use crate::scene::{CUBE_FACES, Scene, VERTEX_LAYOUT};

/// Mirrors `SHADOW_NEAR` in shaders/light.wgsl.
const NEAR: f32 = 0.15;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ShadowView {
    view_proj: Mat4,
}

pub struct Shadows {
    pub maps: TextureView,
    pub sampler: Sampler,
}

impl Shadows {
    pub fn new(gpu: &Gpu, encoder: &mut CommandEncoder, scene: &Scene, resolution: u32) -> Shadows {
        let layers = (MAX_EMITTERS as u32) * CUBE_FACES + MAX_LAMPS as u32;
        let texture = gpu.texture(
            "shadow maps",
            [resolution, resolution, layers],
            TextureDimension::D2,
            DEPTH,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            1,
        );
        let probe = gpu.uniform("shadow view", &ShadowView { view_proj: Mat4::IDENTITY });
        let layout = gpu.layout("shadow view", ShaderStages::VERTEX, &[Bind::Uniform(&probe)]);
        let bias = DepthBiasState { constant: 0, slope_scale: -1.5, clamp: 0.0 };
        let pipeline = gpu.geometry(&gpu.shader("shadow"), "shadow_vs", None, &[&layout], &[Some(VERTEX_LAYOUT)], &[], None, bias);

        for (layer, view_proj) in views(scene) {
            let uniform = gpu.uniform("shadow view", &ShadowView { view_proj });
            let group = gpu.bind("shadow view", &layout, &[Bind::Uniform(&uniform)]);
            let view = texture.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            });
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &view,
                    depth_ops: Some(Operations { load: LoadOp::Clear(0.0), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            scene.draw(&mut pass);
        }
        Shadows {
            maps: texture.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() }),
            sampler: gpu.device.create_sampler(&SamplerDescriptor {
                label: Some("shadow"),
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                compare: Some(CompareFunction::GreaterEqual),
                ..Default::default()
            }),
        }
    }
}

/// Layer and matrix of every map. The cube's faces match `cube_face` in shaders/light.wgsl.
fn views(scene: &Scene) -> Vec<(u32, Mat4)> {
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(std::f32::consts::FRAC_PI_2, 1.0, NEAR);
    let faces = [(Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Y), (Vec3::Y, Vec3::NEG_Z), (Vec3::NEG_Y, Vec3::Z), (Vec3::Z, Vec3::Y), (Vec3::NEG_Z, Vec3::Y)];
    let mut out = vec![];
    for (i, e) in scene.emitters.iter().enumerate() {
        for (f, (forward, up)) in faces.iter().enumerate() {
            out.push((i as u32 * CUBE_FACES + f as u32, proj * glam::camera::rh::view::look_to_mat4(e.position, *forward, *up)));
        }
    }
    out.extend(scene.lamps.iter().map(|l| (l.shadow as u32, l.view_proj)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader picks a face and a place on it by hand; the maps are drawn with matrices. They must agree.
    fn cube_face(d: Vec3) -> (Vec3, usize) {
        let a = d.abs();
        if a.x >= a.y && a.x >= a.z {
            (Vec3::new(if d.x > 0.0 { d.z } else { -d.z }, -d.y, a.x), usize::from(d.x <= 0.0))
        } else if a.y >= a.z {
            (Vec3::new(-d.x, if d.y > 0.0 { d.z } else { -d.z }, a.y), if d.y > 0.0 { 2 } else { 3 })
        } else {
            (Vec3::new(if d.z > 0.0 { -d.x } else { d.x }, -d.y, a.z), if d.z > 0.0 { 4 } else { 5 })
        }
    }

    #[test]
    fn cube_faces_match_their_matrices() {
        let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(std::f32::consts::FRAC_PI_2, 1.0, NEAR);
        let faces = [(Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Y), (Vec3::Y, Vec3::NEG_Z), (Vec3::NEG_Y, Vec3::Z), (Vec3::Z, Vec3::Y), (Vec3::NEG_Z, Vec3::Y)];
        for d in [
            Vec3::new(3.0, 1.0, -2.0),
            Vec3::new(-3.0, 1.0, 2.0),
            Vec3::new(1.0, 4.0, 2.0),
            Vec3::new(1.0, -4.0, 2.0),
            Vec3::new(1.0, -2.0, 5.0),
            Vec3::new(1.0, 2.0, -5.0),
        ] {
            let (s, face) = cube_face(d);
            let q = proj * glam::camera::rh::view::look_to_mat4(Vec3::ZERO, faces[face].0, faces[face].1) * d.extend(1.0);
            let uv = (q.x / q.w, -q.y / q.w);
            assert!((uv.0 - s.x / s.z).abs() < 1e-5 && (uv.1 - s.y / s.z).abs() < 1e-5, "{d}: {uv:?} {s} face {face}");
            assert!((q.z / q.w - NEAR / s.z).abs() < 1e-5);
        }
    }
}
