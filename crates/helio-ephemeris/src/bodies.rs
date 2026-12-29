//! The bodies of the real sky (docs/simulation/reference/constants.md and ORB-M6).

use alloc::vec::Vec;

use helio_frames::BodyId;
use helio_math::DVec3;
use helio_units::{cubic_kilometers, kilometers};

use crate::rotation::Rotation;
use crate::{Body, Place};

/// GM in km³/s². The Earth and the Moon move about their common center, in proportion to the other's.
const EARTH: f64 = 398_600.435_507;
const MOON: f64 = 4_902.800_118;

/// The place of a table in the file.
const EARTH_AND_MOON: usize = 3;
const MOON_FROM_BOTH: usize = 10;

/// Name, GM in km³/s², mean radius in km and sphere of influence in km. A system pulls as one mass at its barycenter, and its
/// ground is that of the planet. The order is that in which forces are summed: the Sun, the planets, then moons.
const REAL: [(&str, f64, f64, Option<f64>); 11] = [
    ("sun", 132_712_440_041.279, 695_700.0, None),
    ("mercury", 22_031.868_551, 2_439.4, Some(112e3)),
    ("venus", 324_858.592, 6_051.8, Some(616e3)),
    ("earth", EARTH, 6_371.008_4, Some(925e3)),
    ("mars system", 42_828.375_816, 3_389.50, Some(577e3)),
    ("jupiter system", 126_712_764.1, 69_911.0, Some(48.2e6)),
    ("saturn system", 37_940_584.841_8, 58_232.0, Some(54.6e6)),
    ("uranus system", 5_794_556.4, 25_362.0, Some(51.8e6)),
    ("neptune system", 6_836_527.100_58, 24_622.0, Some(86.7e6)),
    ("pluto system", 975.5, 1_188.3, Some(3.29e6)),
    ("moon", MOON, 1_737.4, Some(66.2e3)),
];

pub fn real(rotations: Vec<Rotation>) -> (Vec<Body>, Vec<Place>) {
    let place = |number: usize| match REAL[number].0 {
        "earth" => Place::sum(DVec3::ZERO, &[(EARTH_AND_MOON, 1.0), (MOON_FROM_BOTH, -MOON / EARTH)]),
        "moon" => Place::sum(DVec3::ZERO, &[(EARTH_AND_MOON, 1.0), (MOON_FROM_BOTH, 1.0)]),
        // The others have their own table, at the same place in the file as here.
        _ => Place::sum(DVec3::ZERO, &[(number, 1.0)]),
    };
    let body = |(row, rotation): (&(&str, f64, f64, Option<f64>), Rotation)| Body {
        name: row.0.into(),
        gm: cubic_kilometers(row.1),
        radius: kilometers(row.2),
        sphere: row.3.map(kilometers),
        planet: (row.0 == "moon").then_some(BodyId(EARTH_AND_MOON as u16)),
        rotation: Some(rotation),
    };
    (REAL.iter().zip(rotations).map(body).collect(), (0..REAL.len()).map(place).collect())
}
