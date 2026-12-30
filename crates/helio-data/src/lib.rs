//! What never changes while a campaign runs: the planets, the ground and the definitions, with one fingerprint of all of it
//! (docs/tech/01, section 4).
#![no_std]
extern crate alloc;

use alloc::sync::Arc;

use helio_content::Content;
use helio_ephemeris::Ephemeris;
use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_terrain::TileStore;

/// The fingerprint of the planets, terrain and content that a World was made with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DataHash(pub u64);

impl Hashed for DataHash {
    fn walk(&self, d: &mut Digest) {
        d.word(self.0);
    }
}

/// A new content pack makes a new one, which a logged command adopts.
pub struct StaticData {
    pub ephemeris: Ephemeris,
    pub terrain: Arc<TileStore>,
    pub content: Arc<Content>,
    hash: DataHash,
}

impl StaticData {
    pub fn new(ephemeris: Ephemeris, terrain: Arc<TileStore>, content: Arc<Content>) -> StaticData {
        let mut d = Digest::default();
        d.word(ephemeris.digest());
        d.word(terrain.hash());
        d.word(content.hash);
        StaticData { hash: DataHash(d.finish()), ephemeris, terrain, content }
    }

    /// The planets alone, for craft that coast among them. The fingerprint is theirs.
    pub fn planets(ephemeris: Ephemeris) -> StaticData {
        StaticData { hash: DataHash(ephemeris.digest()), ephemeris, terrain: Arc::default(), content: Arc::default() }
    }

    pub fn hash(&self) -> DataHash {
        self.hash
    }
}
