//! One file per pass. A pass owns its pipelines and its own images, is created once at load
//! (no pipeline is made afterwards, REN-10), and records commands when asked.

pub mod bounce;
pub mod gbuffer;
pub mod glare;
pub mod lighting;
pub mod meter;
pub mod output;
pub mod plume;
pub mod reduced_flash;
pub mod shadows;
pub mod steam;
pub mod steam_grid;
pub mod steam_light;
pub mod steam_march;
mod steam_noise;
mod steam_solid;
pub mod taa;
