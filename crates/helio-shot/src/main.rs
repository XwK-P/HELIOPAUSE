//! `helio-shot`: draws pictures of the stand on a machine with no window or graphics card.
//!
//! helio-shot --out out/a.png [--camera hero] [--at 3.0] [--size 1280x720]
//!            [--camera A,C --exposure 0.05,0.1]  several pictures of the same moment
//!            [--from -1.0 --fps 30 --every 1]   run and save a sequence instead of one moment
//!            [--firing 14]        simulate a test of this many seconds; times count from the ignition command
//!            [--chamber 1.0]      or hold the engine at a level
//!            [--bias -1]          stops brighter or darker
//!            [--local-eye 0]      no part of the eye adapts by itself
//!            [--quality minimum]  or any other name in the game's menu; slow without a graphics card

mod args;
mod cameras;
mod firing;
mod png_file;

use args::Args;
use firing::Subject;
use helio_render::gpu::Gpu;
use helio_render::{Camera, Exposure, Renderer, Site};
use helio_shape::{EngineShape, StandLayout};

fn main() {
    let args = Args::from_env();
    let gpu = open_gpu();
    let layout = StandLayout::default();
    let engine = EngineShape::default();
    let started = std::time::Instant::now();
    let site = Site { layout, engine, rated: firing::rated_exhaust() };
    let mut renderer = Renderer::new(gpu.clone(), args.size, wgpu::TextureFormat::Rgba8UnormSrgb, site, args.quality);
    eprintln!("load {:.1} s", started.elapsed().as_secs_f32());

    renderer.local_eye = args.local_eye.unwrap_or(renderer.local_eye);
    let mut studio = Studio::new(gpu, renderer, args.size);
    let cameras: Vec<_> = args.cameras.iter().map(|name| cameras::named(name)).collect();
    let mut exposures: Vec<_> = args.exposures.iter().map(|e| Exposure::Fixed(*e as f32)).collect();
    if exposures.is_empty() {
        exposures.push(if args.every > 0 { Exposure::Eye(args.bias) } else { Exposure::Settled(args.bias) });
    }
    studio.renderer.exposure = exposures[0];
    let mut subject = if args.firing > 0.0 { Subject::firing(args.firing) } else { Subject::held(args.chamber) };
    let steps = ((args.at - args.from) * args.fps).round() as i64;
    let stem = args.out.trim_end_matches(".png");
    let mut saved = 0;
    for step in 0..=steps {
        let t = args.from + step as f64 / args.fps;
        studio.renderer.advance(&subject.at(t), (1.0 / args.fps) as f32);
        if args.every > 0 {
            studio.draw(&cameras[0]);
            if step % args.every == 0 || step == steps {
                studio.save(&format!("{stem}-{saved:04}.png"), t);
                saved += 1;
            }
        } else if steps - step < args.settle {
            // A picture settles over several frames, so the ones before it are drawn too.
            studio.draw(&cameras[0]);
        }
    }
    if args.every > 0 {
        return;
    }
    let several = cameras.len() * exposures.len() > 1;
    for (name, camera) in args.cameras.iter().zip(&cameras) {
        for exposure in &exposures {
            studio.renderer.exposure = *exposure;
            // Time stands still, and only the new exposure and camera are taken over.
            for _ in 0..if several { args.settle } else { 0 } {
                studio.renderer.advance(&subject.at(args.at), 0.0);
                studio.draw(camera);
            }
            let path = match exposure {
                _ if !several => args.out.clone(),
                Exposure::Fixed(e) => format!("{stem}-{name}-{e}.png"),
                _ => format!("{stem}-{name}.png"),
            };
            studio.save(&path, args.at);
        }
    }
}

/// The renderer and what it draws on.
struct Studio {
    gpu: Gpu,
    renderer: Renderer,
    target: wgpu::Texture,
    took: f32,
}

impl Studio {
    fn new(gpu: Gpu, renderer: Renderer, size: [u32; 2]) -> Studio {
        let target = gpu.texture(
            "shot",
            [size[0], size[1], 1],
            wgpu::TextureDimension::D2,
            wgpu::TextureFormat::Rgba8UnormSrgb,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            1,
        );
        Studio { gpu, renderer, target, took: 0.0 }
    }

    fn draw(&mut self, camera: &Camera) {
        let began = std::time::Instant::now();
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        self.renderer.draw(&mut encoder, camera, &self.target.create_view(&Default::default()));
        self.gpu.queue.submit([encoder.finish()]);
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("the graphics driver stopped");
        self.took = began.elapsed().as_secs_f32();
    }

    fn save(&self, path: &str, t: f64) {
        png_file::save(&self.gpu, &self.target, path);
        eprintln!("{path}  t={t:.2}  {:.2} s  exposure {:.5}", self.took, self.renderer.exposure_now());
    }
}

fn open_gpu() -> Gpu {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("no graphics driver, not even a software one");
    let info = adapter.get_info();
    eprintln!("{} ({:?})", info.name, info.backend);
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("helio-shot"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .expect("the graphics driver refused a device");
    Gpu { device, queue }
}
