//! ART-11: glare moves light about and makes none, and a dim thing gives the same share of it as a bright one.
//!
//! The glare pass turns a picture into a veil of scattered light, and the last pass lays that veil over the picture.

use conformance_night_engine_look::look::mean;
use conformance_night_engine_look::screen::encoded;
use conformance_register::{largest, not_here, report};
use conformance_views::studio::read_light;
use helio_render::frame::FrameUniform;
use helio_render::gpu::{Bind, DEPTH, Gpu, HDR, half_float};
use helio_render::passes::glare::GlarePass;
use helio_render::passes::output::OutputPass;
use helio_render::profile::Work;
use wgpu::*;

use crate::{check, quantities};

const SIZE: [u32; 2] = [512, 288];
/// The card stands in the middle of a black picture, 64 by 48 pixels.
const CARD: [std::ops::Range<u32>; 2] = [224..288, 120..168];
/// The renderer's images hold light this many times darker than it goes to the screen, whose white is 1.
const HEADROOM: f32 = 8.0;
/// Light of a gray card and of a bright one in those images.
const CARDS: [f32; 2] = [0.18 / HEADROOM, 1_800.0 / HEADROOM];

#[test]
fn glare_makes_no_light_and_knows_no_threshold() {
    let missing = |why: &str| quantities("ART-11").for_each(|row| not_here("ART-11", &row, why));
    check("glare::glare_makes_no_light_and_knows_no_threshold", missing, |studio| {
        let [gray, bright] = CARDS.map(|light| scattered(&studio.gpu, light));
        let change = largest([gray, bright].map(|(total, _)| (total - 1.0).abs()));
        report("ART-11", "change of the total light in the glare pass, gray or bright card", 100.0 * change);
        let differs = 100.0 * (bright.1 / gray.1 - 1.0).abs();
        report("ART-11", "difference of the share scattered from a bright card to that from a gray one", differs);
        let [gray, bright] = [CARDS[0], BRIGHT_VEIL].map(|veil| laid_over(&studio.gpu, veil));
        println!("the last pass takes {:.2}% of a gray veil and {:.2}% of a bright one", 100.0 * gray, 100.0 * bright);
        let differs = 100.0 * (bright / gray - 1.0).abs();
        report("ART-11", "difference of the share of a bright veil that is laid over the picture to that of a gray one", differs);
    });
}

/// A veil 10 times as bright as the screen's white. A tenth of one that is much brighter would be white on the screen.
const BRIGHT_VEIL: f32 = 10.0 / HEADROOM;
/// Pictures that are the same all over need no more pixels than the noise has.
const FEW: [u32; 2] = [NOISE, NOISE];
/// Pixels of the noise from which the renderer takes its chances, across and down.
const NOISE: u32 = 128;

/// The share of a veil that the last pass lays over a black picture.
///
/// The screen shows no light but a curve of it. So this looks for the picture that looks the same and has a veil as bright
/// as itself, which changes nothing.
fn laid_over(gpu: &Gpu, veil: f32) -> f64 {
    let (layout, frame) = frame(gpu);
    let pass = OutputPass::new(gpu, &layout, HDR);
    let depth = gpu.target("nothing solid", FEW, DEPTH);
    let everything = even(gpu, 1.0);
    let shown = |light: f32, veil: f32| {
        let light = even(gpu, light);
        let groups = pass.groups(gpu, &[light.clone(), light], &even(gpu, veil), &depth, &[everything.clone(), everything.clone()]);
        let screen = gpu.texture("screen", [FEW[0], FEW[1], 1], TextureDimension::D2, HDR, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, 1);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        pass.run(&mut Work::new(&mut encoder, None), &frame, &groups[0], &screen.create_view(&Default::default()));
        gpu.queue.submit([encoder.finish()]);
        // The last pass may round each pixel up or down by chance. The mean of what is written to the screen knows better.
        mean(read_light(gpu, &screen).iter().map(|p| encoded(f64::from(p[1]))))
    };
    let wanted = shown(0.0, veil);
    let (mut darker, mut brighter) = (0.0, veil);
    for _ in 0..20 {
        let middle = (darker + brighter) / 2.0;
        // not a limit: which way to go on
        if shown(middle, middle) < wanted { darker = middle } else { brighter = middle }
    }
    f64::from(darker / veil)
}

/// An image with the same light everywhere.
fn even(gpu: &Gpu, light: f32) -> TextureView {
    filled(gpu, FEW, |_, _| light)
}

/// An image with this light at each place.
fn filled(gpu: &Gpu, size: [u32; 2], light: impl Fn(u32, u32) -> f32) -> TextureView {
    let places = (0..size[1]).flat_map(|y| (0..size[0]).map(move |x| (x, y)));
    let pixels: Vec<u16> = places.map(|(x, y)| light(x, y)).flat_map(|light| [light, light, light, 1.0].map(half_float)).collect();
    let image = gpu.texture("made up", [size[0], size[1], 1], TextureDimension::D2, HDR, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, 1);
    gpu.upload(&image, 0, bytemuck::cast_slice(&pixels), size[0] * 8);
    image.create_view(&Default::default())
}

/// All light after the glare pass over all before, and the share of it that lies outside the card.
fn scattered(gpu: &Gpu, card: f32) -> (f64, f64) {
    let picture = filled(gpu, SIZE, |x, y| if CARD[0].contains(&x) && CARD[1].contains(&y) { card } else { 0.0 });
    let (layout, frame) = frame(gpu);
    let pass = GlarePass::new(gpu, &layout);
    let images = pass.images(gpu, SIZE, &[picture.clone(), picture.clone()], &picture);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    pass.run(&mut Work::new(&mut encoder, None), &frame, &images, 0);
    gpu.queue.submit([encoder.finish()]);

    // The veil is half as wide and half as high, so each of its pixels stands for four.
    let veil = read_light(gpu, images.veil().texture());
    let before = f64::from(card) * (CARD[0].len() * CARD[1].len()) as f64 / 4.0;
    let on_card = |i: usize| CARD[0].contains(&(i as u32 % (SIZE[0] / 2) * 2)) && CARD[1].contains(&(i as u32 / (SIZE[0] / 2) * 2));
    let sum = |outside: bool| veil.iter().enumerate().filter(|(i, _)| !outside || !on_card(*i)).map(|(_, p)| f64::from(p[1])).sum::<f64>();
    (sum(false) / before, sum(true) / before)
}

/// What every pass reads besides its images: a picture without one before it.
fn frame(gpu: &Gpu) -> (BindGroupLayout, BindGroup) {
    let uniform = FrameUniform { exposure: 1.0, size: glam::Vec2::new(SIZE[0] as f32, SIZE[1] as f32), ..Default::default() };
    let sampler = |filter, address| {
        gpu.device.create_sampler(&SamplerDescriptor {
            mag_filter: filter,
            min_filter: filter,
            address_mode_u: address,
            address_mode_v: address,
            ..Default::default()
        })
    };
    let [clamp, repeat, nearest] = [
        sampler(FilterMode::Linear, AddressMode::ClampToEdge),
        sampler(FilterMode::Linear, AddressMode::Repeat),
        sampler(FilterMode::Nearest, AddressMode::ClampToEdge),
    ];
    // Not by chance at all: every square of 16 pixels has all 256 values once.
    let noise =
        gpu.texture("noise", [NOISE, NOISE, 1], TextureDimension::D2, TextureFormat::Rgba8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, 1);
    let values: Vec<u8> = (0..NOISE * NOISE).flat_map(|i| [(i / NOISE % 16 * 16 + i % 16) as u8; 4]).collect();
    gpu.upload(&noise, 0, &values, NOISE * 4);
    let (buffer, noise) = (gpu.uniform("frame", &uniform), noise.create_view(&Default::default()));
    let binds = [Bind::Uniform(&buffer), Bind::Sampler(&clamp), Bind::Sampler(&repeat), Bind::Sampler(&nearest), Bind::Tex(&noise, TextureViewDimension::D2)];
    let layout = gpu.layout("frame", ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE, &binds);
    let group = gpu.bind("frame", &layout, &binds);
    (layout, group)
}
