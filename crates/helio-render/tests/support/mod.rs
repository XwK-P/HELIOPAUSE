//! A device without a screen, and the numbers inside its images.
#![allow(dead_code)]

use helio_packets::Plume;
use helio_render::gpu::Gpu;
use helio_render::passes::steam::{Steam, SteamQuality};
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};
use helio_shape::{EngineShape, StandLayout};
use wgpu::*;

pub const SMALL: SteamQuality =
    SteamQuality { cells: [48, 24, 32], noise: 32, light_sweeps: 8, march_scale: 2, every_ray: false, march_steps: 64, least_step: 1.0 / 40.0 };

/// `None` on a machine with no graphics driver at all.
pub fn gpu() -> Option<Gpu> {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("SKIPPED: no graphics driver here, not even a software one");
        return None;
    };
    let (device, queue) =
        pollster::block_on(adapter.request_device(&DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() })).expect("a device");
    Some(Gpu { device, queue })
}

pub fn engine() -> EngineShape {
    EngineShape::default()
}

pub fn steam(gpu: &Gpu, quality: SteamQuality) -> Steam {
    Steam::new(gpu, &StandLayout::default(), &engine(), quality)
}

pub fn seen(chamber: f64, vent: f64, wind: [f64; 2]) -> Seen {
    let engine = EngineFx { phase: EnginePhase::Mainstage, chamber, plume: rated(), ..Default::default() };
    Seen {
        engines: vec![engine],
        stand: StandFx { deluge_flow: 200.0, tank_vent: vent, ..Default::default() },
        air: SiteAir { wind, ..Default::default() },
        ..Default::default()
    }
}

pub fn read_buffer(gpu: &Gpu, copy: impl FnOnce(&mut CommandEncoder, &Buffer), size: u64) -> Vec<u8> {
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some("readback"),
        size,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    copy(&mut encoder, &buffer);
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("readable"));
    gpu.device.poll(PollType::wait_indefinitely()).expect("the driver answers");
    buffer.get_mapped_range(..).expect("readable").to_vec()
}

/// The exhaust of the engine worked in docs/simulation/missions/first-static-firing.md.
pub fn rated() -> Plume {
    Plume {
        exit_radius: 0.240,
        separation_radius: 0.240,
        exit_pressure: 0.767 * 101_325.0,
        exit_temperature: 2196.0,
        exit_mach: 2.51,
        gamma: 1.171,
        gas_constant: 345.0,
        ambient_pressure: 101_325.0,
        mass_flow: 44.9,
        ..Default::default()
    }
}

/// Every texel of an image or a grid whose texels take `N` bytes, x fastest.
fn read_texels<const N: usize>(gpu: &Gpu, texture: &Texture) -> Vec<[u8; N]> {
    let size = texture.size();
    let line = size.width as usize * N;
    let row = (line as u32).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(size.height) };
    let bytes = read_buffer(
        gpu,
        |encoder, buffer| encoder.copy_texture_to_buffer(texture.as_image_copy(), TexelCopyBufferInfo { buffer, layout }, size),
        u64::from(row) * u64::from(size.height * size.depth_or_array_layers),
    );
    bytes.chunks_exact(row as usize).flat_map(|r| r[..line].as_chunks::<N>().0.to_vec()).collect()
}

/// Every pixel of an 8-bit picture.
pub fn read_rgba(gpu: &Gpu, texture: &Texture) -> Vec<[u8; 4]> {
    read_texels(gpu, texture)
}

/// Every pixel of an image of two 32-bit floats.
pub fn read_pairs(gpu: &Gpu, texture: &Texture) -> Vec<[f32; 2]> {
    read_texels::<8>(gpu, texture).iter().map(|t| [0, 4].map(|i| f32::from_le_bytes([t[i], t[i + 1], t[i + 2], t[i + 3]]))).collect()
}

/// The finest level of one of the solver's buffers.
pub fn read_numbers(gpu: &Gpu, from: &Buffer, cells: [u32; 3]) -> Vec<f32> {
    let size = u64::from(cells.iter().product::<u32>()) * 4;
    let bytes = read_buffer(gpu, |encoder, buffer| encoder.copy_buffer_to_buffer(from, 0, buffer, 0, size), size);
    bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
}

/// Every texel of an image or a grid of four half-size floats, x fastest.
pub fn read_grid(gpu: &Gpu, view: &TextureView) -> Vec<[f32; 4]> {
    read_texels::<8>(gpu, view.texture()).iter().map(|t| [0, 2, 4, 6].map(|i| half(u16::from_le_bytes([t[i], t[i + 1]])))).collect()
}

fn half(bits: u16) -> f32 {
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let (exponent, fraction) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023) / 1024.0);
    sign * match exponent {
        0 => fraction * 2f32.powi(-14),
        31 => {
            if fraction == 0.0 {
                f32::INFINITY
            } else {
                f32::NAN
            }
        }
        e => (1.0 + fraction) * 2f32.powi(e - 15),
    }
}
