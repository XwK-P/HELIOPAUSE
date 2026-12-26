//! The sound of the stand, for the browser's audio thread.

use helio_audio::{SCENE_VALUES, Synth};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Sound {
    synth: Synth,
    both: Vec<f32>,
}

#[wasm_bindgen]
impl Sound {
    #[wasm_bindgen(constructor)]
    pub fn new(rate: u32) -> Result<Sound, JsError> {
        let synth = Synth::new(rate);
        if synth.sample_rate() != rate {
            return Err(JsError::new("the speakers run at a rate that the game can't make"));
        }
        Ok(Sound { synth, both: vec![0.0; 256] })
    }

    /// Takes over one frame, as made by `Game.sound`.
    pub fn describe(&mut self, values: &[f32]) {
        if let Ok(values) = <[f32; SCENE_VALUES]>::try_from(values) {
            self.synth.set_scene_values(values);
        }
    }

    /// The next frame belongs to a new scene. The last one fades out, with whatever was still on its
    /// way to the ear.
    pub fn start_over(&mut self) {
        self.synth.scene += 1;
    }

    /// Fills one block for each ear.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.both.resize(2 * left.len(), 0.0);
        self.synth.render(&mut self.both);
        for ((l, r), both) in left.iter_mut().zip(right).zip(self.both.as_chunks::<2>().0) {
            (*l, *r) = (both[0], both[1]);
        }
    }
}
