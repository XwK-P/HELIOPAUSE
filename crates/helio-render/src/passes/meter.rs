//! Measures the picture's brightness and moves the exposure as an eye would.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR};

const BINS: usize = 128;
/// These two mirror shaders/meter.wgsl.
const BINS_PER_STOP: f32 = 4.0;
const DARKEST: f32 = -14.0;
const BYTES: u64 = BINS as u64 * 4;
/// Results on their way back from the graphics card.
const SLOTS: usize = 3;

const FREE: u8 = 0;
const WAITING: u8 = 1;
const READY: u8 = 2;

struct Slot {
    buffer: Buffer,
    state: Arc<AtomicU8>,
}

pub struct MeterPass {
    layout: BindGroupLayout,
    pipeline: ComputePipeline,
    bins: Buffer,
    slots: Vec<Slot>,
    pending: Option<usize>,
    /// Pixels at each brightness, as last read back.
    histogram: Option<Vec<u32>>,
}

impl MeterPass {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout) -> MeterPass {
        let buffer = |label, usage| gpu.device.create_buffer(&BufferDescriptor { label: Some(label), size: BYTES, usage, mapped_at_creation: false });
        let bins = buffer("brightness bins", BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST);
        let any = gpu.target("any", [1, 1], HDR);
        let layout = gpu.layout("meter", ShaderStages::COMPUTE, &[Bind::Tex(&any, TextureViewDimension::D2), Bind::StorageRw(&bins)]);
        let pipeline = gpu.compute(&gpu.shader("meter"), "meter_cs", &[frame_layout, &layout]);
        let slots = (0..SLOTS)
            .map(|_| Slot { buffer: buffer("brightness readback", BufferUsages::MAP_READ | BufferUsages::COPY_DST), state: Arc::new(AtomicU8::new(FREE)) })
            .collect();
        MeterPass { layout, pipeline, bins, slots, pending: None, histogram: None }
    }

    pub fn group(&self, gpu: &Gpu, lit: &TextureView) -> BindGroup {
        gpu.bind("meter", &self.layout, &[Bind::Tex(lit, TextureViewDimension::D2), Bind::StorageRw(&self.bins)])
    }

    pub fn run(&mut self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, size: [u32; 2]) {
        encoder.clear_buffer(&self.bins, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("meter"), ..Default::default() });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, frame, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.dispatch_workgroups(size[0].div_ceil(16), size[1].div_ceil(16), 1);
        }
        self.pending = self.slots.iter().position(|s| s.state.load(Ordering::Acquire) == FREE);
        if let Some(i) = self.pending {
            encoder.copy_buffer_to_buffer(&self.bins, 0, &self.slots[i].buffer, 0, BYTES);
        }
    }

    /// Asks for the last result and takes in any that has arrived. Call once per frame, after the
    /// frame's commands were submitted.
    pub fn collect(&mut self) {
        if let Some(i) = self.pending.take() {
            let state = self.slots[i].state.clone();
            state.store(WAITING, Ordering::Release);
            self.slots[i].buffer.map_async(MapMode::Read, .., move |r| state.store(if r.is_ok() { READY } else { FREE }, Ordering::Release));
        }
        for slot in &self.slots {
            if slot.state.load(Ordering::Acquire) == READY {
                if let Ok(view) = slot.buffer.get_mapped_range(..) {
                    self.histogram = Some(view.as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect());
                }
                slot.buffer.unmap();
                slot.state.store(FREE, Ordering::Release);
            }
        }
    }

    /// The exposure an eye would settle at for the last measured picture.
    pub fn target(&self) -> Option<f32> {
        self.histogram.as_deref().and_then(settled)
    }
}

/// The exposure for a picture with this many samples at each brightness. The eye takes its bearing from the
/// whole view, and averages square roots: a fire that fills the view closes it down, and the same fire as
/// a speck a kilometer away leaves it open for the stars.
fn settled(histogram: &[u32]) -> Option<f32> {
    let total = histogram.iter().sum::<u32>() as f32;
    if total == 0.0 {
        return None;
    }
    let root = |bin: usize| ((DARKEST + (bin as f32 + 0.5) / BINS_PER_STOP) * 0.5).exp2();
    let mean = histogram.iter().enumerate().map(|(i, n)| root(i) * *n as f32).sum::<f32>() / total;
    Some((EXPOSURE_AT_ONE * mean.powf(-2.0 * SHARE_FOLLOWED)).min(BRIGHTEST_EXPOSURE))
}

/// Share of a change in brightness, in stops, that the whole eye follows. The rest is seen: a dark night
/// looks darker than a floodlit stand. Tuned by judgment against the direction sheet, 4.8.
const SHARE_FOLLOWED: f32 = 0.65;
/// Exposure for a view that shows 1 cd/m² everywhere. Tuned by judgment with it.
const EXPOSURE_AT_ONE: f32 = 0.069;
/// Exposure for the darkest night: starlit ground is just visible.
const BRIGHTEST_EXPOSURE: f32 = 45.0;

/// How the eye follows: quickly toward brighter, slowly back to the dark (direction sheet, 4.8).
#[derive(Clone, Copy, Debug, Default)]
pub struct Adaptation {
    /// Log2 of the exposure.
    stops: Option<f32>,
    /// Stops regained since the last bright moment, less what small flashes took back.
    regained: f32,
}

impl Adaptation {
    pub fn follow(&mut self, target: f32, dt: f32) -> f32 {
        let goal = target.log2();
        let Some(now) = self.stops else {
            self.stops = Some(goal);
            return target;
        };
        let gap = goal - now;
        let step = if gap < 0.0 {
            gap * (1.0 - (-dt / 0.28).exp())
        } else {
            let speed = if self.regained < 3.0 { 2.0 } else { 0.27 };
            (gap * (1.0 - (-dt / 0.4).exp())).min(speed * dt)
        };
        // A flame that flutters gives back only what it takes.
        self.regained = (self.regained + step).max(0.0);
        self.stops = Some(now + step);
        (now + step).exp2()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: f32, target: f32, seconds: f32) -> f32 {
        let mut eye = Adaptation::default();
        eye.follow(start, 0.0);
        let mut e = start;
        for _ in 0..(seconds * 60.0) as u32 {
            e = eye.follow(target, 1.0 / 60.0);
        }
        e.log2()
    }

    /// ART-06: within half a stop in a second, never past the goal.
    #[test]
    fn settles_fast_toward_brighter() {
        let e = after(1.0, 1.0 / 1024.0, 1.0);
        assert!((-10.0..-9.5).contains(&e), "{e}");
    }

    /// ART-07: three stops in 1.5 s, then no faster than one stop in 3 s.
    #[test]
    fn returns_slowly_to_the_dark() {
        let early = after(1.0 / 1024.0, 1.0, 1.5) + 10.0;
        assert!((2.4..3.4).contains(&early), "{early}");
        let later = after(1.0 / 1024.0, 1.0, 7.5) + 10.0;
        assert!(later - early < 2.0 && later - early > 1.2, "{later}");
    }

    /// A flutter of a quarter stop must not win the eye its fast first stops again and again.
    #[test]
    fn flutter_does_not_hurry_the_dark() {
        let mut eye = Adaptation::default();
        eye.follow(1.0 / 1024.0, 0.0);
        let mut e = -10.0_f32;
        for i in 0..600 {
            let goal = if i % 10 == 0 { e - 0.25 } else { 0.0 };
            e = eye.follow(goal.exp2(), 1.0 / 60.0).log2();
        }
        assert!(e < -4.0, "{e}");
    }
}
