//! Experiment X-04 (docs/tech/09): can a patch of terrain be drawn without a graphics card, how long does a picture take,
//! and do two kinds of processor draw the same one? It draws what docs/tech/03 plans for a view near the ground, and
//! nothing in the game uses it.

mod gpu;
mod tiles;

use std::time::Instant;

use glam::{DVec3, Mat4, Vec3, Vec4, dvec2, dvec3};
use gpu::{DEPTH, Gpu, HDR, Images};
use tiles::{EARTH, HEIGHTS, Look, ROW, Tile, ground, select};

/// Mirrors `Frame` in patch.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Frame {
    view_proj: Mat4,
    forward: Vec4,
    right: Vec4,
    up: Vec4,
    sun: Vec4,
    eye: Vec4,
    wrapped: Vec4,
    cascades: [Mat4; 4],
}

/// Mirrors `Tile` in patch.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct TileUniform {
    u: Vec4,
    v: Vec4,
    up: Vec4,
    range: f32,
    texel: f32,
    wrapped: [f32; 2],
}

/// Height over the ground, how far down the camera looks, and where dust rises: how far ahead and how far below the eye.
const VIEWS: [(&str, f64, f64, [f32; 2]); 3] = [("low", 2.0, 0.04, [45.0, 3.0]), ("middle", 600.0, 0.35, [900.0, 420.0]), ("high", 60_000.0, 0.45, [9e4, 5e4])];
const WRAP: f64 = 4096.0;

fn look(over: f64, down: f64, size: [u32; 2]) -> Look {
    let uv = dvec2(0.0123, 0.0217);
    let eye = ground(uv, over);
    let up = eye.normalize();
    let level = up.cross(dvec3(0.35, 0.0, 1.0)).normalize();
    let forward = (up.cross(level) - up * down).normalize();
    let right = forward.cross(up).normalize();
    // 60 degrees from top to bottom.
    let tall = 0.577_350_269_189_625_8;
    let half = dvec2(tall * f64::from(size[0]) / f64::from(size[1]), tall);
    Look { eye, axes: [forward, right, right.cross(forward)], half, pixel: 2.0 * tall / f64::from(size[1]) }
}

/// Depth is 1 at 0.1 m and 0 at infinity.
fn projection(look: &Look) -> Mat4 {
    let [f, r, u] = look.axes.map(|a| a.as_vec3());
    let (w, h) = (look.half.x as f32, look.half.y as f32);
    let column = |i: usize| Vec4::new(r[i] / w, u[i] / h, 0.0, f[i]);
    Mat4::from_cols(column(0), column(1), column(2), Vec4::new(0.0, 0.0, 0.1, 0.0))
}

fn frame(look: &Look) -> Frame {
    let sun = dvec3(0.75, 0.26, -0.45).normalize();
    let across = sun.cross(DVec3::Y).normalize().as_vec3();
    let (sun, high) = (sun.as_vec3(), across.cross(sun.as_vec3()));
    let forward = look.axes[0].as_vec3();
    let cascades = [40.0f32, 400.0, 4_000.0, 40_000.0].map(|r| {
        let turn = Mat4::from_cols(
            Vec3::new(across.x / r, high.x / r, sun.x / (r * 8.0)).extend(0.0),
            Vec3::new(across.y / r, high.y / r, sun.y / (r * 8.0)).extend(0.0),
            Vec3::new(across.z / r, high.z / r, sun.z / (r * 8.0)).extend(0.0),
            Vec4::new(0.0, 0.0, 0.5, 1.0),
        );
        turn * Mat4::from_translation(-forward * r * 0.8)
    });
    let wrapped = [look.eye.x.rem_euclid(WRAP) as f32, look.eye.z.rem_euclid(WRAP) as f32];
    Frame {
        view_proj: projection(look),
        forward: forward.extend(0.0),
        right: (look.axes[1] * look.half.x).as_vec3().extend(0.0),
        up: (look.axes[2] * look.half.y).as_vec3().extend(0.0),
        // The exposure of a sunny day.
        sun: sun.extend(1.0 / 22_000.0),
        eye: (look.eye / EARTH).as_vec3().extend(EARTH as f32),
        wrapped: Vec4::new(wrapped[0], wrapped[1], 0.0, 0.0),
        cascades,
    }
}

type Filled = (Vec<f32>, Vec<[f32; 8]>);

/// Heights and vertices of every tile, worked out on all processors.
fn fill(tiles: &[Tile], eye: DVec3) -> Filled {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let parts: Vec<Vec<(usize, Filled)>> = std::thread::scope(|scope| {
        let work = |k: usize| move || tiles.iter().enumerate().skip(k).step_by(threads).map(|(i, t)| (i, t.fill(eye))).collect();
        let running: Vec<_> = (0..threads).map(|k| scope.spawn(work(k))).collect();
        running.into_iter().map(|r| r.join().expect("a tile")).collect()
    });
    let mut all: Vec<_> = parts.into_iter().flatten().collect();
    all.sort_by_key(|(i, _)| *i);
    let mut out = (Vec::with_capacity(tiles.len() * HEIGHTS * HEIGHTS), Vec::with_capacity(tiles.len() * ROW * ROW));
    for (_, (heights, vertices)) in all {
        out.0.extend(heights);
        out.1.extend(vertices);
    }
    out
}

fn uniforms(tiles: &[Tile], look: &Look, dust: [f32; 2]) -> Vec<TileUniform> {
    let one = |t: &Tile| {
        let [u, v, up] = t.axes().map(|a| a.as_vec3());
        let middle = up.as_dvec3() * EARTH;
        let wrapped = [middle.x.rem_euclid(WRAP) as f32, middle.z.rem_euclid(WRAP) as f32];
        // The first tile's spare numbers say where the dust is.
        TileUniform { u: u.extend(dust[0]), v: v.extend(dust[1]), up: up.extend(0.0), range: t.range(look) as f32, texel: (t.width() / 256.0) as f32, wrapped }
    };
    tiles.iter().map(one).collect()
}

struct Options {
    view: usize,
    size: [u32; 2],
    frames: u32,
    out: String,
}

fn options() -> Result<Options, String> {
    let mut o = Options { view: 0, size: [640, 360], frames: 3, out: "patch.png".into() };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or(format!("{arg} needs a value"))?;
        let number = |s: &str| s.parse::<u32>().map_err(|_| format!("{s} is not a number"));
        match arg.as_str() {
            "--view" => o.view = VIEWS.iter().position(|v| v.0 == value).ok_or("views are low, middle and high")?,
            "--size" => {
                let (w, h) = value.split_once('x').ok_or("a size is like 640x360")?;
                o.size = [number(w)?, number(h)?];
            }
            "--frames" => o.frames = number(&value)?.max(1),
            "--out" => o.out = value,
            _ => return Err(format!("unknown option {arg}")),
        }
    }
    Ok(o)
}

fn save(path: &str, size: [u32; 2], pixels: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), size[0], size[1]);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header()?.write_image_data(pixels)?;
    Ok(())
}

/// FNV-1a, to compare pictures at a glance.
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let o = options()?;
    let start = Instant::now();
    let gpu = Gpu::open()?;
    let (name, over, down, dust) = VIEWS[o.view];
    let look = look(over, down, o.size);
    let tiles = select(&look);
    let deepest = tiles.iter().map(|t| t.level).max().unwrap_or(0);
    let (heights, vertices) = fill(&tiles, look.eye);
    println!("{name}: {} tiles down to level {deepest}, heights in {:.1} s", tiles.len(), start.elapsed().as_secs_f64());
    let images = Images::new(&gpu, o.size, tiles.len() as u32, HDR, DEPTH);
    let scene = gpu::Scene::new(&gpu, &frame(&look), &uniforms(&tiles, &look, dust), &vertices, &heights, &images);
    println!("ready to draw after {:.1} s", start.elapsed().as_secs_f64());
    let mut pixels = Vec::new();
    for i in 0..o.frames {
        let start = Instant::now();
        pixels = scene.draw(&gpu, &images);
        println!("picture {}: {:.2} s, fingerprint {:016x}", i + 1, start.elapsed().as_secs_f64(), fingerprint(&pixels));
    }
    save(&o.out, o.size, &pixels)?;
    Ok(())
}
