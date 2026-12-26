//! Times groups of passes on the graphics card, where it can time itself.
//!
//! Every pass writes down when it ended. A group's time is what its last pass adds to the end of everything
//! before it, so work that overlaps on the card is counted once, in the group that ends last. Apple's cards and
//! browsers read their clock only at the edges of passes that do some work, so no pass is made just to read it,
//! save the one that `watch` needs.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use wgpu::*;

use crate::gpu::Gpu;

/// Readings per frame: one where the first pass starts and one where each ends. A frame has about forty passes.
const MOST: u32 = 96;
/// Results come back a few frames late. A frame that finds no free buffer isn't timed.
const IN_FLIGHT: usize = 4;

/// Time on the graphics card, ms.
pub type Times = Vec<(&'static str, f32)>;

pub struct Profiler {
    set: QuerySet,
    resolved: Buffer,
    returns: Vec<Return>,
    /// Which of `returns` this frame goes into.
    slot: Option<usize>,
    /// Readings taken in this frame.
    taken: u32,
    /// Each group's name, and how many readings had been taken when it ended.
    groups: Vec<(&'static str, u32)>,
    ms_per_tick: f32,
}

struct Return {
    buffer: Buffer,
    groups: Vec<(&'static str, u32)>,
    state: Arc<AtomicU8>,
}

const FREE: u8 = 0;
const FILLED: u8 = 1;
const MAPPING: u8 = 2;
const READY: u8 = 3;
const LOST: u8 = 4;

impl Profiler {
    /// None if this graphics card or browser doesn't time its own work.
    pub fn new(gpu: &Gpu) -> Option<Profiler> {
        if !gpu.device.features().contains(Features::TIMESTAMP_QUERY) {
            return None;
        }
        let bytes = u64::from(MOST) * 8;
        let buffer = |usage| gpu.device.create_buffer(&BufferDescriptor { label: Some("profile"), size: bytes, usage, mapped_at_creation: false });
        Some(Profiler {
            set: gpu.device.create_query_set(&QuerySetDescriptor { label: Some("profile"), ty: QueryType::Timestamp, count: MOST }),
            resolved: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            returns: (0..IN_FLIGHT)
                .map(|_| Return { buffer: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ), groups: vec![], state: Arc::new(AtomicU8::new(FREE)) })
                .collect(),
            slot: None,
            taken: 0,
            groups: vec![],
            ms_per_tick: gpu.queue.get_timestamp_period() * 1e-6,
        })
    }

    /// Starts a frame, before its first pass.
    pub fn begin(&mut self) {
        // Buffers filled in earlier frames have been submitted by now.
        for r in &mut self.returns {
            if r.state.load(Ordering::Acquire) == FILLED {
                r.state.store(MAPPING, Ordering::Release);
                let state = r.state.clone();
                r.buffer.slice(..).map_async(MapMode::Read, move |result| state.store(if result.is_ok() { READY } else { LOST }, Ordering::Release));
            }
        }
        self.slot = self.returns.iter().position(|r| r.state.load(Ordering::Acquire) == FREE);
        self.taken = 0;
        self.groups.clear();
    }

    /// The readings for the next pass: the frame's first also says when it starts.
    fn next(&mut self) -> Option<(&QuerySet, Option<u32>, u32)> {
        if self.slot.is_none() || self.taken.max(1) == MOST {
            return None;
        }
        let start = (self.taken == 0).then_some(0);
        let end = self.taken.max(1);
        self.taken = end + 1;
        Some((&self.set, start, end))
    }

    /// Everything since the last mark belongs to `name`.
    pub fn mark(&mut self, name: &'static str) {
        self.groups.push((name, self.taken));
    }

    /// Times passes that somebody else recorded since the last mark, once they are done with `onto`. It loads and
    /// stores that image once, which takes a tenth of a millisecond or so.
    pub fn watch(&mut self, encoder: &mut CommandEncoder, onto: &TextureView, name: &'static str) {
        Work::new(encoder, Some(self)).render(name, &[Some(color(onto, LoadOp::Load))], None);
        self.mark(name);
    }

    /// Ends the frame, after its last pass.
    pub fn end(&mut self, encoder: &mut CommandEncoder) {
        let Some(slot) = self.slot.take() else {
            return;
        };
        if self.taken == 0 {
            return;
        }
        encoder.resolve_query_set(&self.set, 0..self.taken, &self.resolved, 0);
        let r = &mut self.returns[slot];
        encoder.copy_buffer_to_buffer(&self.resolved, 0, &r.buffer, 0, u64::from(self.taken) * 8);
        r.groups.clone_from(&self.groups);
        r.state.store(FILLED, Ordering::Release);
    }

    /// The times of an earlier frame, once each.
    pub fn collect(&mut self) -> Option<Times> {
        let r = self.returns.iter().find(|r| r.state.load(Ordering::Acquire) == READY)?;
        let ticks: Vec<u64> = {
            let view = r.buffer.slice(..).get_mapped_range().ok()?;
            view.as_chunks::<8>().0.iter().map(|b| b.iter().rev().fold(0, |n, byte| n << 8 | u64::from(*byte))).collect()
        };
        r.buffer.unmap();
        r.state.store(FREE, Ordering::Release);
        Some(shares(&ticks, &r.groups).map(|(name, ticks)| (name, ticks as f32 * self.ms_per_tick)).collect())
    }
}

/// What each group adds to the end of everything before it. `ticks` are the frame's start and the end of each pass.
fn shares(ticks: &[u64], groups: &[(&'static str, u32)]) -> impl Iterator<Item = (&'static str, u64)> {
    let mut latest = ticks[0];
    let mut from = 1;
    groups.iter().map(move |(name, to)| {
        let to = (*to as usize).max(from);
        // Metal gives the highest number for a reading that failed.
        let end = ticks[from..to].iter().copied().filter(|t| *t != u64::MAX).fold(latest, u64::max);
        from = to;
        (*name, end - std::mem::replace(&mut latest, end))
    })
}

/// Commands being recorded, and the clock that times their passes while profiling.
pub struct Work<'a> {
    pub encoder: &'a mut CommandEncoder,
    clock: Option<&'a mut Profiler>,
}

impl<'a> Work<'a> {
    pub fn new(encoder: &'a mut CommandEncoder, clock: Option<&'a mut Profiler>) -> Work<'a> {
        Work { encoder, clock }
    }

    pub fn compute(&mut self, label: &str) -> ComputePass<'_> {
        let timestamp_writes = self.clock.as_mut().and_then(|clock| clock.next()).map(|(query_set, start, end)| ComputePassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: start,
            end_of_pass_write_index: Some(end),
        });
        self.encoder.begin_compute_pass(&ComputePassDescriptor { label: Some(label), timestamp_writes })
    }

    pub fn render(
        &mut self,
        label: &str,
        color_attachments: &[Option<RenderPassColorAttachment>],
        depth_stencil_attachment: Option<RenderPassDepthStencilAttachment>,
    ) -> RenderPass<'_> {
        let timestamp_writes = self.clock.as_mut().and_then(|clock| clock.next()).map(|(query_set, start, end)| RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: start,
            end_of_pass_write_index: Some(end),
        });
        self.encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments,
            depth_stencil_attachment,
            timestamp_writes,
            ..Default::default()
        })
    }

    /// The passes since the last mark go under this name in a benchmark. The mirror's go under the same names.
    pub fn mark(&mut self, name: &'static str) {
        if let Some(clock) = &mut self.clock {
            clock.mark(name);
        }
    }
}

/// An image to draw into.
pub fn color(view: &TextureView, load: LoadOp<Color>) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load, store: StoreOp::Store } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_work_counts_once() {
        // The second group starts while the first still runs, the third ends before the second does, and one
        // reading failed.
        let ticks = [100, 130, 150, 180, u64::MAX, 170, 200];
        let groups = [("a", 3), ("b", 5), ("c", 6), ("nothing", 6), ("d", 7)];
        let shares: Vec<_> = shares(&ticks, &groups).collect();
        assert_eq!(shares, [("a", 50), ("b", 30), ("c", 0), ("nothing", 0), ("d", 20)]);
    }
}
