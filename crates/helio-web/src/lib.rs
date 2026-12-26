//! The browser version: the same renderer, simulation and sound as the desktop game, in a page.
//!
//! `page/` holds the page itself: its look, the pointer and keys, and the audio device. This crate
//! does the rest. `cargo run -p helio-web` puts both into one folder of files.
#![cfg(target_arch = "wasm32")]

mod game;
mod screen;
mod sound;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(message: &str);
    /// Milliseconds since the page opened.
    #[wasm_bindgen(js_namespace = performance)]
    fn now() -> f64;
}

/// Runs once, when the page has loaded this file.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|panic| error(&panic.to_string())));
}
