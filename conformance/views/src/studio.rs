//! A graphics device made of software, and the game's own renderer on it.

use glam::DVec3;
use helio_core::{Runner, Seen, World};
use helio_render::gpu::Gpu;
use helio_render::{Camera, Quality, Renderer, Site};
use helio_shape::{EngineShape, Mesh, StandLayout};
use wgpu::*;

use crate::picture::Picture;

/// The renderer hands over plain light, and `Picture` encodes it for the screen. Given an sRGB image, Mesa's driver would
/// encode it with `rsqrtps`, a quick guess at 1/√x that may differ from one processor to the next.
const PLAIN: TextureFormat = TextureFormat::Rgba16Float;

/// The renderer moves steam by no more than this at a time, s, and drops the rest without a word.
pub const LONGEST_STEP: f64 = 0.05;

pub struct Studio {
    pub gpu: Gpu,
    /// The driver and its version.
    pub driver: String,
}

impl Studio {
    /// Fails where there is no software driver. A real graphics card is never taken instead: it draws other pixels.
    ///
    /// # Panics
    /// If there is such a driver and it is broken, because that must not pass for a machine without one.
    pub fn open() -> Result<Studio, String> {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
        let adapters = pollster::block_on(instance.enumerate_adapters(Backends::VULKAN));
        let adapter = adapters.into_iter().find(|a| a.get_info().device_type == DeviceType::Cpu).ok_or("no software graphics driver")?;
        let info = adapter.get_info();
        let wanted = DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() };
        let (device, queue) = pollster::block_on(adapter.request_device(&wanted)).expect("the software driver gives a device");
        Ok(Studio { gpu: Gpu { device, queue }, driver: format!("{}, {}", info.name, info.driver_info) })
    }

    /// The scene of the night engine, with more parts standing in it if there are any.
    pub fn night_stand(&self, size: [u32; 2], props: Option<&Mesh>) -> Stage {
        let site = Site { layout: StandLayout::default(), engine: EngineShape::default(), rated: Runner::new(World::night_stand(1)).rated_exhaust() };
        let renderer = match props {
            Some(props) => Renderer::with_props(self.gpu.clone(), size, PLAIN, site, Quality::CHECK, props),
            None => Renderer::new(self.gpu.clone(), size, PLAIN, site, Quality::CHECK),
        };
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
        let target = self.gpu.texture("picture", [size[0], size[1], 1], TextureDimension::D2, PLAIN, usage, 1);
        Stage { gpu: self.gpu.clone(), renderer, target }
    }
}

/// The renderer and the image it draws into.
pub struct Stage {
    gpu: Gpu,
    pub renderer: Renderer,
    target: Texture,
}

impl Stage {
    /// Moves steam and exposure on by `dt` seconds, to the moment that `seen` shows.
    pub fn advance(&mut self, seen: &Seen, dt: f64) {
        // not a limit: a check that asks for more would see steam that falls behind the engine
        if dt > LONGEST_STEP {
            panic!("the renderer can't move steam by {dt} s in one step");
        }
        self.renderer.advance(seen, dt as f32);
    }

    /// Draws one picture and waits for it.
    ///
    /// # Panics
    /// If the renderer made light that is not a number. Its last step turns that into black, so the picture wouldn't show it.
    pub fn draw(&mut self, camera: &Camera) {
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        self.renderer.draw(&mut encoder, camera, &self.target.create_view(&Default::default()));
        self.finish(encoder);
        // not a limit: the panic fails the check that draws
        if self.read(self.renderer.inside().lit.texture()).iter().flatten().any(|c| c.is_nan()) {
            panic!("the renderer's light is not a number in some pixels");
        }
    }

    fn finish(&self, encoder: CommandEncoder) {
        self.gpu.queue.submit([encoder.finish()]);
        self.gpu.device.poll(PollType::wait_indefinitely()).expect("the software driver answers");
    }

    /// From now on, draws pictures of another size. The scene and its steam go on as they are.
    pub fn resize(&mut self, size: [u32; 2]) {
        self.renderer.resize(size);
        self.target = self.gpu.texture("picture", [size[0], size[1], 1], TextureDimension::D2, PLAIN, self.target.usage(), 1);
    }

    pub fn size(&self) -> [u32; 2] {
        [self.target.width(), self.target.height()]
    }

    /// The last picture as a screen shows it.
    pub fn picture(&self) -> Picture {
        Picture::of_light(self.target.width() as usize, &self.read(&self.target))
    }

    /// Every pixel of one of the renderer's images of light.
    pub fn read(&self, from: &Texture) -> Vec<[f32; 4]> {
        read_light(&self.gpu, from)
    }

    /// The last picture's depth, 1 close by and 0 where nothing solid stands.
    pub fn depth(&self) -> Vec<f32> {
        let bytes = read_bytes(&self.gpu, self.renderer.inside().depth.texture(), 4);
        bytes.as_chunks::<4>().0.iter().map(|t| f32::from_le_bytes(*t)).collect()
    }

    /// How far hot air bent each line of sight of the last picture, in radians to the right and down.
    pub fn bend(&mut self) -> Vec<[f32; 2]> {
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
        let [width, height] = self.size();
        let bend = self.gpu.texture("bend", [width, height, 1], TextureDimension::D2, TextureFormat::Rg32Float, usage, 1);
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        self.renderer.draw_bend(&mut encoder, &bend.create_view(&Default::default()));
        self.finish(encoder);
        let bytes = read_bytes(&self.gpu, &bend, 8);
        bytes.as_chunks::<8>().0.iter().map(|t| [[t[0], t[1], t[2], t[3]], [t[4], t[5], t[6], t[7]]].map(f32::from_le_bytes)).collect()
    }
}

/// Every pixel of a half-float image.
pub fn read_light(gpu: &Gpu, from: &Texture) -> Vec<[f32; 4]> {
    let bytes = read_bytes(gpu, from, 8);
    bytes.as_chunks::<8>().0.iter().map(|t| [0, 2, 4, 6].map(|i| half(u16::from_le_bytes([t[i], t[i + 1]])))).collect()
}

fn read_bytes(gpu: &Gpu, from: &Texture, pixel: u32) -> Vec<u8> {
    let size = from.size();
    let row = (size.width * pixel).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
    let total = u64::from(row) * u64::from(size.height);
    let buffer = gpu.device.create_buffer(&BufferDescriptor { label: Some("readback"), size: total, usage, mapped_at_creation: false });
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(size.height) };
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(from.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout }, size);
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("the picture can be read"));
    gpu.device.poll(PollType::wait_indefinitely()).expect("the software driver answers");
    let mapped = buffer.get_mapped_range(..).expect("the picture can be read").to_vec();
    mapped.chunks_exact(row as usize).flat_map(|line| line[..(size.width * pixel) as usize].to_vec()).collect()
}

/// A camera from where it stands, what it looks at, both in meters, and its angle of view from top to bottom.
pub fn camera(position: [f64; 3], target: [f64; 3], degrees: f64) -> Camera {
    Camera { position: DVec3::from_array(position), target: DVec3::from_array(target), fov: degrees.to_radians() as f32 }
}

fn half(bits: u16) -> f32 {
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let (exponent, fraction) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023) / 1024.0);
    sign * match exponent {
        0 => fraction * 2f32.powi(-14),
        31 if bits & 1023 == 0 => f32::INFINITY,
        31 => f32::NAN,
        e => (1.0 + fraction) * 2f32.powi(e - 15),
    }
}
