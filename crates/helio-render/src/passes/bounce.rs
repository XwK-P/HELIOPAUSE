//! Light that reaches a surface after bouncing once off the stand or the ground.
//!
//! Neither the stand nor the places of its lights move, so what each light sends to each point of a
//! coarse grid by way of the scene is worked out once at load. Each frame only adds these up,
//! weighted by how bright each light is now.

use glam::Vec3;
use helio_shape::MaterialId;
use wgpu::*;

use crate::frame::{EmitterUniform, LampUniform, MAX_EMITTERS};
use crate::gpu::{Gpu, half_float};
use crate::scene::Scene;
use crate::trace::Tracer;

/// Mirrors `BOUNCE_LOW` and `BOUNCE_HIGH` in shaders/bounce.wgsl.
const LOW: Vec3 = Vec3::new(-13.0, 0.3, -11.0);
const HIGH: Vec3 = Vec3::new(25.0, 19.3, 11.0);
const GRID: [usize; 3] = [20, 10, 12];
const POINTS: usize = GRID[0] * GRID[1] * GRID[2];
const RAYS: usize = 48;
/// Every piece of fire, then all lamps together.
const LIGHTS: usize = MAX_EMITTERS + 1;
/// A second and later bounces, as a share of the first.
const LATER_BOUNCES: f32 = 1.25;

/// Mean light and its direction, per unit of a light's candela.
type Sent = [f32; 4];

pub struct Bounce {
    textures: [Texture; 3],
    pub views: [TextureView; 3],
    sent: Vec<[Sent; LIGHTS]>,
    tint: Vec3,
}

impl Bounce {
    pub fn new(gpu: &Gpu, scene: &Scene) -> Bounce {
        let size = GRID.map(|n| n as u32);
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let textures = [0, 1, 2].map(|_| gpu.texture("bounced light", size, TextureDimension::D3, TextureFormat::Rgba16Float, usage, 1));
        let views = [0, 1, 2].map(|i: usize| textures[i].create_view(&Default::default()));
        // Rust, sand and scorched concrete all take a little blue out.
        Bounce { textures, views, sent: kept(scene), tint: Vec3::new(1.08, 0.99, 0.88) }
    }

    /// Adds up the grid for this frame's lights, times `exposure`.
    pub fn update(&self, gpu: &Gpu, emitters: &[EmitterUniform], lamps: &[LampUniform], scene: &Scene, exposure: f32) {
        let mut colors = [Vec3::ZERO; LIGHTS];
        for (c, e) in colors.iter_mut().zip(emitters) {
            *c = e.intensity * self.tint * exposure;
        }
        if let (Some(now), Some(full)) = (lamps.first(), scene.lamps.first()) {
            colors[MAX_EMITTERS] = now.intensity / full.intensity.max_element().max(1e-6) * self.tint * exposure;
        }
        let mut texels: [Vec<[u16; 4]>; 3] = [0, 1, 2].map(|_| Vec::with_capacity(POINTS));
        for point in &self.sent {
            let mut sum = [[0.0f32; 4]; 3];
            for (sent, color) in point.iter().zip(&colors) {
                for (channel, s) in sum.iter_mut().enumerate() {
                    for (a, b) in s.iter_mut().zip(sent) {
                        *a += b * color[channel];
                    }
                }
            }
            for (out, s) in texels.iter_mut().zip(sum) {
                out.push(s.map(half_float));
            }
        }
        for (texture, data) in self.textures.iter().zip(&texels) {
            gpu.upload(texture, 0, bytemuck::cast_slice(data), GRID[0] as u32 * 8);
        }
    }
}

fn position(i: usize) -> Vec3 {
    let cell = [i % GRID[0], i / GRID[0] % GRID[1], i / (GRID[0] * GRID[1])];
    let t = Vec3::from_array(std::array::from_fn(|k| cell[k] as f32 / (GRID[k] - 1) as f32));
    LOW + (HIGH - LOW) * t
}

/// The same light as last time, if `HELIO_KEEP` names a folder and nothing solid has moved. Only saves
/// time while we work on the picture.
#[cfg(not(target_arch = "wasm32"))]
fn kept(scene: &Scene) -> Vec<[Sent; LIGHTS]> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let Some(folder) = std::env::var_os("HELIO_KEEP") else { return gather(scene) };
    let mut hash = DefaultHasher::new();
    for v in &scene.mesh.vertices {
        (v.position.map(f32::to_bits), v.material).hash(&mut hash);
    }
    bytemuck::bytes_of(&scene.emitters).hash(&mut hash);
    bytemuck::cast_slice::<_, u8>(&scene.lamps).hash(&mut hash);
    (POINTS, RAYS, LIGHTS, REFLECTANCES.map(|(_, share)| share.to_bits())).hash(&mut hash);
    let path = std::path::Path::new(&folder).join(format!("bounce-{:016x}", hash.finish()));
    if let Ok(bytes) = std::fs::read(&path)
        && bytes.len() == POINTS * size_of::<[Sent; LIGHTS]>()
    {
        let numbers: Vec<Sent> = bytemuck::pod_collect_to_vec(&bytes);
        return numbers.as_chunks().0.to_vec();
    }
    let sent = gather(scene);
    if let Err(e) = std::fs::write(&path, bytemuck::cast_slice::<_, u8>(sent.as_flattened())) {
        eprintln!("{}: {e}", path.display());
    }
    sent
}

#[cfg(target_arch = "wasm32")]
fn kept(scene: &Scene) -> Vec<[Sent; LIGHTS]> {
    gather(scene)
}

fn gather(scene: &Scene) -> Vec<[Sent; LIGHTS]> {
    let tracer = Tracer::new(&scene.mesh);
    let one = |i: usize| gather_at(&tracer, scene, position(i), i);
    #[cfg(target_arch = "wasm32")]
    return (0..POINTS).map(one).collect();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::scope(|s| {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(16);
        let share = POINTS.div_ceil(threads);
        let parts: Vec<_> = (0..threads)
            .map(|t| {
                let one = &one;
                s.spawn(move || (t * share..((t + 1) * share).min(POINTS)).map(one).collect::<Vec<_>>())
            })
            .collect();
        parts.into_iter().flat_map(|p| p.join().expect("a light tracing thread stopped")).collect()
    })
}

fn gather_at(tracer: &Tracer, scene: &Scene, from: Vec3, index: usize) -> [Sent; LIGHTS] {
    let mut sent = [[0.0; 4]; LIGHTS];
    let turn = index as f32 * 2.399;
    for r in 0..RAYS {
        // Directions spread evenly over the sphere, turned differently at each point.
        let y = 1.0 - 2.0 * (r as f32 + 0.5) / RAYS as f32;
        let (sin, cos) = (r as f32 * 2.399_963 + turn).sin_cos();
        let around = (1.0 - y * y).sqrt();
        let dir = Vec3::new(around * cos, y, around * sin);
        let Some(hit) = tracer.hit(from, dir, 120.0) else { continue };
        let place = from + dir * hit.distance + hit.normal * 0.02;
        let color = reflectance(hit.material) / std::f32::consts::PI * LATER_BOUNCES;
        let weight = 4.0 * std::f32::consts::PI / RAYS as f32;
        for (light, s) in sent.iter_mut().enumerate() {
            let arriving = illuminance(tracer, scene, light, place, hit.normal);
            if arriving > 0.0 {
                let l = arriving * color * weight;
                s[0] += l * 0.282_095;
                for (k, d) in dir.to_array().into_iter().enumerate() {
                    s[k + 1] += l * 0.488_603 * d;
                }
            }
        }
    }
    sent
}

/// Lux at a surface from one light of one candela; from all lamps for the last light.
fn illuminance(tracer: &Tracer, scene: &Scene, light: usize, p: Vec3, n: Vec3) -> f32 {
    let from_point = |q: Vec3, size: f32| {
        let to = q - p;
        let d2 = to.length_squared().max(size * size);
        let facing = n.dot(to) / d2.sqrt();
        if facing <= 0.0 || tracer.blocked(p, q) { 0.0 } else { facing / d2 }
    };
    if light < MAX_EMITTERS {
        let e = &scene.emitters[light];
        return from_point(e.position, e.radius);
    }
    scene
        .lamps
        .iter()
        .map(|l| {
            // The beam's edge as `lamp_beam` in shaders/light.wgsl draws it.
            let inside = (p - l.position).normalize_or(Vec3::Y).dot(l.direction);
            let t = ((inside - l.cos_outer) / (l.cos_inner - l.cos_outer)).clamp(0.0, 1.0);
            let edge = t * t * (3.0 - 2.0 * t);
            if t <= 0.0 { 0.0 } else { l.intensity.max_element() * edge * edge * from_point(l.position + l.direction * 0.4, 0.1) }
        })
        .sum()
}

/// Share of light a material sends back, on average over its texture (shaders/materials.wgsl) where the fire's
/// light falls on it: the slab by the trench is wet and scorched.
const REFLECTANCES: [(MaterialId, f32); 32] = [
    (MaterialId::Concrete, 0.15),
    (MaterialId::Ground, 0.16),
    (MaterialId::PaintedSteel, 0.22),
    (MaterialId::BareSteel, 0.36),
    (MaterialId::RustySteel, 0.10),
    (MaterialId::NickelAlloy, 0.42),
    (MaterialId::FrostedAluminum, 0.65),
    (MaterialId::Copper, 0.35),
    (MaterialId::Rubber, 0.03),
    (MaterialId::LampGlass, 0.10),
    (MaterialId::Grating, 0.30),
    (MaterialId::SafetyPaint, 0.21),
    (MaterialId::Stencil, 0.42),
    (MaterialId::Apron, 0.07),
    (MaterialId::WhitePaint, 0.42),
    (MaterialId::RedPaint, 0.09),
    (MaterialId::OlivePaint, 0.10),
    (MaterialId::ScorchedSteel, 0.07),
    (MaterialId::Galvanized, 0.33),
    (MaterialId::RedMarker, 0.10),
    (MaterialId::AmberMarker, 0.10),
    (MaterialId::Window, 0.10),
    (MaterialId::DarkGlass, 0.02),
    (MaterialId::Rock, 0.18),
    (MaterialId::Foliage, 0.09),
    (MaterialId::Wood, 0.14),
    (MaterialId::Hill, 0.09),
    (MaterialId::GaugeFace, 0.50),
    (MaterialId::Primer, 0.08),
    (MaterialId::FadedRed, 0.09),
    (MaterialId::LitEnamel, 0.50),
    (MaterialId::WhiteCard, 0.99),
];

fn reflectance(material: u32) -> f32 {
    REFLECTANCES[material as usize].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_material_has_its_own_reflectance() {
        for (i, (material, share)) in REFLECTANCES.into_iter().enumerate() {
            assert!(material as usize == i && (0.0..1.0).contains(&share), "{material:?}");
        }
    }
}
