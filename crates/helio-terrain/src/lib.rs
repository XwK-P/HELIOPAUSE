//! How high the ground is (docs/tech/03, section 5). The core and the picture ask the same tiles, so a leg stands where the
//! ground is drawn.
//!
//! It is empty until The Moon. Until then every body's reference surface is its ground.
#![no_std]
extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_frames::BodyId;
use helio_math::DVec3;

/// A square of a body's ground: a side of the cube around it, how often that is halved, and which of the squares it then is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileId {
    pub body: BodyId,
    pub side: u8,
    pub level: u8,
    pub x: u32,
    pub y: u32,
}

/// The heights that are known. Its hash covers what the data is, and not which tiles are in memory.
#[derive(Clone, Debug, Default)]
pub struct TileStore {
    bodies: BTreeMap<BodyId, Arc<Vec<u8>>>,
    hash: u64,
}

impl TileStore {
    pub fn hash(&self) -> u64 {
        self.hash
    }

    /// Whether this body has heights at all.
    pub fn knows(&self, body: BodyId) -> bool {
        self.bodies.contains_key(&body)
    }

    /// Meters over the reference surface, in a direction from the middle of the body and in its own axes.
    ///
    /// # Errors
    /// The tile that has to be loaded first. The clock waits for it.
    pub fn height(&self, body: BodyId, direction: DVec3) -> Result<f64, TileId> {
        if !self.knows(body) {
            return Ok(0.0);
        }
        let _ = direction;
        unimplemented!("moon/terrain")
    }
}
