//! Checks on the finished picture (docs/direction, night engine firing, section 8). Runs on a software driver.

mod support;

use glam::DVec3;
use helio_render::gpu::Gpu;
use helio_render::{Camera, Exposure, Quality, Renderer, Site};
use helio_seen::Seen;
use helio_shape::{EngineShape, StandLayout};
use support::{gpu, rated, read_rgba};
use wgpu::*;

const SIZE: [u32; 2] = [256, 144];

fn camera() -> Camera {
    Camera { position: DVec3::new(30.0, 1.8, 52.0), target: DVec3::new(4.0, 8.2, 0.0), fov: 26f32.to_radians() }
}

fn renderer(gpu: &Gpu) -> Renderer {
    let site = Site { layout: StandLayout::default(), engine: EngineShape::default(), rated: rated() };
    let mut r = Renderer::new(gpu.clone(), SIZE, TextureFormat::Rgba8UnormSrgb, site, Quality::CHECK);
    r.exposure = Exposure::Fixed(1.0);
    r
}

/// The last of `count` pictures drawn 1/30 s apart.
fn draw(gpu: &Gpu, r: &mut Renderer, seen: &Seen, count: usize) -> Vec<[u8; 4]> {
    let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
    let target = gpu.texture("picture", [SIZE[0], SIZE[1], 1], TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, usage, 1);
    let view = target.create_view(&Default::default());
    for _ in 0..count {
        r.advance(seen, 1.0 / 30.0);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        r.draw(&mut encoder, &camera(), &view);
        gpu.queue.submit([encoder.finish()]);
    }
    read_rgba(gpu, &target)
}

/// ART-01: with every light off, every pixel is black.
#[test]
fn no_light_makes_a_black_picture() {
    let Some(gpu) = gpu() else { return };
    let mut r = renderer(&gpu);
    r.night = 0.0;
    let picture = draw(&gpu, &mut r, &Seen::default(), 4);
    let lit = picture.iter().filter(|p| p[..3] != [0; 3]).count();
    assert_eq!(lit, 0, "pixels with light");
}

/// A lamp-lit stand that nothing moves on doesn't crawl: thin wires and railings settle.
#[test]
fn a_still_view_stands_still() {
    let Some(gpu) = gpu() else { return };
    let mut r = renderer(&gpu);
    let mut seen = Seen::default();
    seen.stand.floodlights = 1.0;
    let before = draw(&gpu, &mut r, &seen, 40);
    let after = draw(&gpu, &mut r, &seen, 1);
    let change = |(a, b): (&[u8; 4], &[u8; 4])| (0..3).map(|i| f64::from(a[i].abs_diff(b[i])).powi(2)).sum::<f64>() / 3.0;
    let rms = (before.iter().zip(&after).map(change).sum::<f64>() / before.len() as f64).sqrt();
    // Tuned by judgment: 2.1 now, and at full size a quarter of a percent of the pixels still change by over 8 of 255.
    assert!(rms < 2.5, "{rms:.2} of 255 from one picture to the next");
}
