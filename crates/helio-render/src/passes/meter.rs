//! Measures the picture's brightness and moves the exposure as an eye would.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use wgpu::*;

use crate::gpu::{Bind, Gpu, HDR};

const BINS: usize = 128;
/// These two mirror shaders/meter.wgsl.
const BINS_PER_STOP: f32 = 4.0;
const DARKEST: f32 = -14.0;
/// One row of bins for the whole picture, then one for its steam alone.
const BYTES: u64 = 2 * BINS as u64 * 4;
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
        let layout = gpu.layout("meter", ShaderStages::COMPUTE, &binds(&any, &[any.clone(), any.clone()], &bins));
        let pipeline = gpu.compute(&gpu.shader("meter"), "meter_cs", &[frame_layout, &layout]);
        let slots = (0..SLOTS).map(|_| Slot {
            buffer: buffer("brightness readback", BufferUsages::MAP_READ | BufferUsages::COPY_DST),
            state: Arc::new(AtomicU8::new(FREE)),
        }).collect();
        MeterPass { layout, pipeline, bins, slots, pending: None, histogram: None }
    }

    pub fn group(&self, gpu: &Gpu, lit: &TextureView, steam: &[TextureView; 2]) -> BindGroup {
        gpu.bind("meter", &self.layout, &binds(lit, steam, &self.bins))
    }

    pub fn run(&mut self, encoder: &mut CommandEncoder, frame: &BindGroup, group: &BindGroup, size: [u32; 2]) {
        encoder.clear_buffer(&self.bins, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("meter"), ..Default::default() });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, frame, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.dispatch_workgroups(size[0].div_ceil(32), size[1].div_ceil(32), 1);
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
                    self.histogram = Some(view.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect());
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

fn binds<'a>(lit: &'a TextureView, steam: &'a [TextureView; 2], bins: &'a Buffer) -> [Bind<'a>; 4] {
    let flat = |view| Bind::Tex(view, TextureViewDimension::D2);
    [flat(lit), Bind::StorageRw(bins), flat(&steam[0]), flat(&steam[1])]
}

/// How many pixels have which brightness.
struct Count<'a>(&'a [u32]);

impl Count<'_> {
    fn total(&self) -> f32 {
        self.0.iter().sum::<u32>() as f32
    }

    /// Brightness that `share` of the pixels stay below.
    fn below(&self, share: f32) -> f32 {
        let mut left = (self.total() * share) as u32;
        for (i, n) in self.0.iter().enumerate() {
            if *n > left {
                return level(i as f32);
            }
            left -= n;
        }
        level(BINS as f32)
    }

    fn typical(&self) -> f32 {
        level(self.0.iter().enumerate().map(|(i, n)| i as f32 * *n as f32).sum::<f32>() / self.total())
    }
}

fn level(bin: f32) -> f32 {
    (DARKEST + (bin + 0.5) / BINS_PER_STOP).exp2()
}

/// Meters what is lit and ignores the fire's own core, which may run to white. The brightest tenth of the
/// steam ends just below white (direction sheet, 4.7), however small it is in the picture.
fn settled(histogram: &[u32]) -> Option<f32> {
    let (all, steam) = histogram.split_at(BINS);
    let (all, steam) = (Count(all), Count(steam));
    if all.total() == 0.0 {
        return None;
    }
    let mut candidates = vec![0.16 / all.typical(), 0.75 / all.below(0.93), 14.0 / all.below(0.995), BRIGHTEST_EXPOSURE];
    let share = steam.total() / all.total();
    if share > 0.0 {
        candidates.push(0.75 / (steam.below(0.9) * (share / STEAM_THAT_COUNTS).min(1.0)));
    }
    Some(candidates.into_iter().fold(f32::MAX, f32::min))
}

/// Less steam than this share of the picture only counts in part.
const STEAM_THAT_COUNTS: f32 = 0.003;

/// Exposure for the darkest night: starlit ground is just visible.
const BRIGHTEST_EXPOSURE: f32 = 45.0;

/// How the eye follows: quickly toward brighter, slowly back to the dark (direction sheet, 4.8).
#[derive(Clone, Copy, Debug, Default)]
pub struct Adaptation {
    /// Log2 of the exposure.
    stops: Option<f32>,
    /// Stops regained since the last bright moment.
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
            self.regained = 0.0;
            gap * (1.0 - (-dt / 0.28).exp())
        } else {
            let speed = if self.regained < 3.0 { 2.0 } else { 0.27 };
            let step = (gap * (1.0 - (-dt / 0.4).exp())).min(speed * dt);
            self.regained += step;
            step
        };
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
}
