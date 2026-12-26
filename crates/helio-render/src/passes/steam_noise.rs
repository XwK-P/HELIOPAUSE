//! The tile of billow noise that gives the steam detail finer than its grid. Made once at load.

use wgpu::*;

use super::steam::dispatch;
use crate::gpu::{Bind, Gpu};

pub fn billows(gpu: &Gpu, size: u32) -> TextureView {
    let mips = size.ilog2() - 2;
    let format = TextureFormat::Rgba8Unorm;
    let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let texture = gpu.texture("billows", [size; 3], TextureDimension::D3, format, usage, mips);
    let level = |mip| texture.create_view(&TextureViewDescriptor { base_mip_level: mip, mip_level_count: Some(1), ..Default::default() });
    let d3 = TextureViewDimension::D3;
    let module = gpu.shader("steam_noise");
    let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("billows") });
    let mut pass = encoder.begin_compute_pass(&Default::default());
    let first = level(0);
    let (layout, group) = gpu.bind_some("make_noise", ShaderStages::COMPUTE, &[Some(Bind::StorageTex(&first, format, d3))]);
    dispatch(&mut pass, &gpu.compute(&module, "make_noise", &[&layout]), &[(0, &group)], [size; 3]);
    let mut finer = first;
    for mip in 1..mips {
        let next = level(mip);
        let (layout, group) = gpu.bind_some("shrink", ShaderStages::COMPUTE, &[Some(Bind::StorageTex(&next, format, d3)), Some(Bind::Tex(&finer, d3))]);
        dispatch(&mut pass, &gpu.compute(&module, "shrink", &[&layout]), &[(0, &group)], [size >> mip; 3]);
        finer = next;
    }
    drop(pass);
    gpu.queue.submit([encoder.finish()]);
    texture.create_view(&Default::default())
}
