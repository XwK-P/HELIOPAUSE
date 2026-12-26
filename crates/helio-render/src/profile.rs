//! Times groups of passes on the graphics card, where it can time itself.
//!
//! The clock is read between passes, so a group's time is the time until the next group could
//! start. Work that overlaps on the card is counted once, in the group that ends last.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use wgpu::*;

use crate::gpu::Gpu;

/// Readings per frame: one before the first group and one after each.
const MOST: u32 = 24;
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
    names: Vec<&'static str>,
    ms_per_tick: f32,
    /// Browsers read the clock only at the edges of passes, so an empty pass is made for it.
    inside_encoders: bool,
}

struct Return {
    buffer: Buffer,
    names: Vec<&'static str>,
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
        let features = gpu.device.features();
        if !features.contains(Features::TIMESTAMP_QUERY) {
            return None;
        }
        let bytes = u64::from(MOST) * 8;
        let buffer = |usage| gpu.device.create_buffer(&BufferDescriptor { label: Some("profile"), size: bytes, usage, mapped_at_creation: false });
        Some(Profiler {
            set: gpu.device.create_query_set(&QuerySetDescriptor { label: Some("profile"), ty: QueryType::Timestamp, count: MOST }),
            resolved: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            returns: (0..IN_FLIGHT)
                .map(|_| Return { buffer: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ), names: vec![], state: Arc::new(AtomicU8::new(FREE)) })
                .collect(),
            slot: None,
            names: vec![],
            ms_per_tick: gpu.queue.get_timestamp_period() * 1e-6,
            inside_encoders: features.contains(Features::TIMESTAMP_QUERY_INSIDE_ENCODERS),
        })
    }

    /// Starts a frame, before its first pass.
    pub fn begin(&mut self, encoder: &mut CommandEncoder) {
        // Buffers filled in earlier frames have been submitted by now.
        for r in &mut self.returns {
            if r.state.load(Ordering::Acquire) == FILLED {
                r.state.store(MAPPING, Ordering::Release);
                let state = r.state.clone();
                r.buffer.slice(..).map_async(MapMode::Read, move |result| state.store(if result.is_ok() { READY } else { LOST }, Ordering::Release));
            }
        }
        self.slot = self.returns.iter().position(|r| r.state.load(Ordering::Acquire) == FREE);
        self.names.clear();
        self.read_clock(encoder, 0);
    }

    /// Everything since the last mark belongs to `name`.
    pub fn mark(&mut self, encoder: &mut CommandEncoder, name: &'static str) {
        if self.names.len() + 1 < MOST as usize {
            self.names.push(name);
            self.read_clock(encoder, self.names.len() as u32);
        }
    }

    fn read_clock(&self, encoder: &mut CommandEncoder, index: u32) {
        if self.slot.is_none() {
            return;
        }
        if self.inside_encoders {
            encoder.write_timestamp(&self.set, index);
        } else {
            let writes = ComputePassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: Some(index), end_of_pass_write_index: None };
            encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("clock"), timestamp_writes: Some(writes) });
        }
    }

    /// Ends the frame, after its last pass.
    pub fn end(&mut self, encoder: &mut CommandEncoder) {
        let Some(slot) = self.slot.take() else {
            return;
        };
        let count = self.names.len() as u32 + 1;
        encoder.resolve_query_set(&self.set, 0..count, &self.resolved, 0);
        let r = &mut self.returns[slot];
        encoder.copy_buffer_to_buffer(&self.resolved, 0, &r.buffer, 0, u64::from(count) * 8);
        r.names.clone_from(&self.names);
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
        let between = |i: usize| ticks[i + 1].saturating_sub(ticks[i]) as f32 * self.ms_per_tick;
        Some(r.names.iter().enumerate().map(|(i, name)| (*name, between(i))).collect())
    }
}
