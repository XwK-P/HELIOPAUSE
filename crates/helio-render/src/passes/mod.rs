//! One file per pass. A pass owns its pipelines and its own images, is created once at load
//! (no pipeline is made afterwards, REN-10), and records commands when asked.

pub mod gbuffer;
pub mod lighting;
pub mod output;
pub mod shadows;
pub mod steam;
mod steam_grid;
pub mod steam_light;
pub mod steam_march;
mod steam_noise;
