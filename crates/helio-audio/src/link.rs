//! Hands frames from the game thread to the audio thread without locks.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use helio_seen::Seen;

use crate::cue::{CUE_VALUES, Cue, Listener, Range};

const SLOTS: usize = 16;

struct Ring {
    slots: [[AtomicU32; CUE_VALUES]; SLOTS],
    written: AtomicUsize,
    read: AtomicUsize,
}

/// The game thread's end.
pub struct SceneSender {
    ring: Arc<Ring>,
    /// How loud and quiet are spread over the speakers.
    pub range: Range,
    /// Number of the scene. With a new one the sound starts over, as with [`crate::Synth::scene`].
    pub scene: u32,
    /// Time of the frames that were refused since the last one that got through, s.
    owed: f64,
}

/// The audio thread's end, for [`crate::Synth::receive`].
pub struct SceneReceiver {
    ring: Arc<Ring>,
}

/// Connects one game thread to one audio thread.
pub fn scene_link() -> (SceneSender, SceneReceiver) {
    let ring =
        Arc::new(Ring { slots: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(0))), written: AtomicUsize::new(0), read: AtomicUsize::new(0) });
    (SceneSender { ring: ring.clone(), range: Range::default(), scene: 0, owed: 0.0 }, SceneReceiver { ring })
}

impl SceneSender {
    /// Call once per video frame. `dt_until_next` is by how many seconds the game went on from the frame before to this one: as long as
    /// that one stayed on screen, and at most 0.1 s. Nobody knows beforehand how long this one will stay, and that is the best guess. So
    /// how fast the clock runs is how far `Seen.time` moved since the frame before, over this number, as it is and not as [`Cue::new`]
    /// cuts it (docs/tech/10, section 2.4). In a pause the seconds go on and the time doesn't. A frame that comes with 0 s is the one
    /// before again. It says nothing about the speed, which stays what it was.
    ///
    /// Returns false when there is no room, because the audio thread is slow or has stopped. The next
    /// frame then takes over the refused one's time, so the synthesizer always gets the latest state.
    pub fn send(&mut self, seen: &Seen, listener: &Listener, dt_until_next: f64) -> bool {
        let written = self.ring.written.load(Ordering::Relaxed);
        if written.wrapping_sub(self.ring.read.load(Ordering::Acquire)) >= SLOTS {
            self.owed += dt_until_next;
            return false;
        }
        let cue = Cue::new(seen, listener, self.range, dt_until_next + std::mem::take(&mut self.owed));
        let values = Cue { scene: self.scene as f32, ..cue }.to_array();
        for (slot, value) in self.ring.slots[written % SLOTS].iter().zip(values) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
        self.ring.written.store(written.wrapping_add(1), Ordering::Release);
        true
    }
}

/// How many numbers describe one frame.
pub const SCENE_VALUES: usize = CUE_VALUES;

/// The same frame as plain numbers, for an audio thread that shares no memory with the game, as in
/// a browser. The other end is [`crate::Synth::set_scene_values`].
pub fn scene_values(seen: &Seen, listener: &Listener, range: Range, dt_until_next: f64) -> [f32; SCENE_VALUES] {
    Cue::new(seen, listener, range, dt_until_next).to_array()
}

impl SceneReceiver {
    pub(crate) fn next(&mut self) -> Option<Cue> {
        let read = self.ring.read.load(Ordering::Relaxed);
        if read == self.ring.written.load(Ordering::Acquire) {
            return None;
        }
        let mut values = [0.0; CUE_VALUES];
        for (value, slot) in values.iter_mut().zip(&self.ring.slots[read % SLOTS]) {
            *value = f32::from_bits(slot.load(Ordering::Relaxed));
        }
        self.ring.read.store(read.wrapping_add(1), Ordering::Release);
        Some(Cue::from_array(values))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_arrive_whole_and_in_order() {
        let (mut sender, mut receiver) = scene_link();
        let game = std::thread::spawn(move || {
            let mut frame = 0;
            while frame < 5_000 {
                let mut seen = Seen::default();
                seen.stand.deluge_flow = f64::from(frame % 1_000);
                seen.stand.tank_vent = f64::from(frame % 1_000) * 0.01;
                if sender.send(&seen, &Listener::default(), 0.016) {
                    frame += 1;
                }
            }
        });
        let mut expected = 0;
        while expected < 5_000 {
            if let Some(cue) = receiver.next() {
                assert_eq!(cue.deluge, (expected % 1_000) as f32);
                assert!((cue.vent - cue.deluge * 0.01).abs() < 1.0e-4);
                expected += 1;
            }
        }
        game.join().unwrap();
    }

    #[test]
    fn a_full_ring_refuses_frames() {
        let (mut sender, mut receiver) = scene_link();
        let mut send = || sender.send(&Seen::default(), &Listener::default(), 0.016);
        assert!((0..SLOTS).all(|_| send()));
        assert!(!send());
        assert!(receiver.next().is_some());
        assert!(send());
    }

    #[test]
    fn after_a_stall_the_latest_state_arrives_with_the_time_of_the_lost_ones() {
        let (mut sender, mut receiver) = scene_link();
        let mut send = |flow: usize| {
            let mut seen = Seen::default();
            seen.stand.deluge_flow = flow as f64;
            sender.send(&seen, &Listener::default(), 0.016)
        };
        let sent = (0..SLOTS + 5).filter(|flow| send(*flow)).count();
        assert_eq!(sent, SLOTS);
        while receiver.next().is_some() {}
        assert!(send(99) && send(100));
        let (late, usual) = (receiver.next().unwrap(), receiver.next().unwrap());
        assert_eq!((late.deluge, usual.deluge), (99.0, 100.0));
        assert!((late.dt - 6.0 * 0.016).abs() < 1.0e-4 && usual.dt == 0.016, "{} {}", late.dt, usual.dt);
    }
}
