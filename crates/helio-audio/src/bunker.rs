//! The sound outside, heard from inside the bunker: a dull thump through the wall, a thin bright
//! leak through the slit, and a small hard room.

use crate::dsp::{Glide, OnePole, Stereo, Svf, TICK};

const WALL_HZ: f32 = 85.0;
/// Pressure that gets through the wall at its lowest notes, and through the slit.
const WALL: f32 = 0.06;
const SLIT: f32 = 0.016;
/// Ways across the room and back, s, and how long a sound takes to fall by 60 dB.
const ROOM_SECONDS: [f32; 8] = [0.0071, 0.0089, 0.0107, 0.0133, 0.0151, 0.0179, 0.0211, 0.0247];
const ROOM_FADE: f32 = 0.22;
const ROOM_SLOTS: usize = 4_096;
/// Notes under this have waves longer than the room is wide, and reach both ears together.
const APART_HZ: f32 = 340.0;

struct RoomPath {
    line: Box<[f32; ROOM_SLOTS]>,
    delay: usize,
    kept: f32,
    plaster: OnePole,
}

pub struct Bunker {
    wall: [[Svf; 2]; 2],
    slit: [[Svf; 2]; 2],
    room: [RoomPath; 8],
    /// What the ears hear differently.
    apart: Svf,
    write: usize,
    inside: Glide,
    idle: bool,
}

impl Bunker {
    pub fn new(rate: f32) -> Self {
        let room = ROOM_SECONDS.map(|seconds| RoomPath {
            line: Box::new([0.0; ROOM_SLOTS]),
            delay: ((seconds * rate) as usize).clamp(1, ROOM_SLOTS - 1),
            kept: (-6.9 * seconds / ROOM_FADE).exp(),
            plaster: OnePole::new(2_600.0, rate),
        });
        Bunker {
            wall: [[Svf::new(WALL_HZ, 0.6, rate), Svf::new(1.6 * WALL_HZ, 0.6, rate)]; 2],
            slit: [[Svf::new(520.0, 0.6, rate), Svf::new(5_200.0, 0.6, rate)]; 2],
            room,
            apart: Svf::new(APART_HZ, 0.7, rate),
            write: 0,
            inside: Glide::default(),
            idle: true,
        }
    }

    pub fn silence(&mut self, indoors: f32) {
        self.room.iter_mut().for_each(|path| path.line.fill(0.0));
        self.inside = Glide::ZERO;
        self.inside.now = indoors;
    }

    pub fn apply(&mut self, indoors: f32, sound: &mut Stereo) {
        self.inside.aim(indoors);
        if indoors <= 0.0 && self.inside.now < 1.0e-5 {
            if !self.idle {
                self.silence(0.0);
                self.idle = true;
            }
            return;
        }
        self.idle = false;
        for i in 0..TICK {
            let outside = [sound.left[i], sound.right[i]];
            let mut heard = [0.0; 2];
            for side in 0..2 {
                let [wall, wall_top] = &mut self.wall[side];
                let [slit, slit_top] = &mut self.slit[side];
                let through = wall_top.step(wall.step(outside[side]).low).low * WALL;
                let leak = slit_top.step(slit.step(outside[side]).high).low * SLIT;
                heard[side] = through + leak;
            }
            let room = self.reflect(heard);
            let inside = self.inside.next();
            let open = (1.0 - inside) * (1.0 - inside);
            let [left, right] = [0.8 * heard[0] + room[0], 0.8 * heard[1] + room[1]];
            let shared = 0.5 * (left + right);
            let apart = self.apart.step(0.5 * (left - right)).high;
            sound.left[i] = open * outside[0] + inside * (shared + apart);
            sound.right[i] = open * outside[1] + inside * (shared - apart);
        }
    }

    /// Eight ways around the room that feed each other.
    #[inline]
    fn reflect(&mut self, heard: [f32; 2]) -> [f32; 2] {
        let slot = self.write % ROOM_SLOTS;
        let back: [f32; 8] = std::array::from_fn(|i| {
            let path = &mut self.room[i];
            path.plaster.low(path.line[self.write.wrapping_sub(path.delay) % ROOM_SLOTS]) * path.kept
        });
        let shared = 0.25 * back.iter().sum::<f32>();
        for (i, path) in self.room.iter_mut().enumerate() {
            path.line[slot] = heard[i % 2] + shared - back[i];
        }
        self.write = self.write.wrapping_add(1);
        [0.25 * (back[0] + back[2] + back[4] + back[6]), 0.25 * (back[1] + back[3] + back[5] + back[7])]
    }
}
