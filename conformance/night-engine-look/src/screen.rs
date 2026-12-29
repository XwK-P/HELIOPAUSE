//! What a picture shows on the screen. Values are shares of display white as written to the screen, in percent.

use std::collections::BTreeSet;

use conformance_register::largest;
use conformance_views::picture::{Picture, light};
use glam::DVec3;
use helio_math::pow;
use helio_shape::MaterialId;

use crate::look::{Facet, Lens, blocked, first_in_sight};

/// How much of the light of display white this pixel shows (IEC 61966-2-1).
pub fn relative_luminance(p: &[u8; 3]) -> f64 {
    0.2126 * light(p[0]) + 0.7152 * light(p[1]) + 0.0722 * light(p[2])
}

/// The value of the gray that is as bright as this pixel, %.
pub fn value(p: &[u8; 3]) -> f64 {
    100.0 * encoded(relative_luminance(p))
}

/// The number, up to 1, that is written to the screen for this share of the light of display white (IEC 61966-2-1).
pub fn encoded(light: f64) -> f64 {
    // not a limit: the two parts of the screen's curve
    if light < 0.003_130_8 { light * 12.92 } else { 1.055 * pow(light, 1.0 / 2.4) - 0.055 }
}

pub fn values(picture: &Picture) -> Vec<f64> {
    picture.pixels.iter().map(value).collect()
}

/// The largest connected area whose pixels all satisfy this, in percent of the picture.
pub fn largest_patch(picture: &Picture, belongs: impl Fn(&[u8; 3]) -> bool) -> f64 {
    let (width, count) = (picture.width, picture.pixels.len());
    let mut open: Vec<bool> = picture.pixels.iter().map(belongs).collect();
    let mut sizes = vec![0u32];
    for start in 0..count {
        let mut patch = 0;
        let mut next = vec![start];
        while let Some(i) = next.pop() {
            if !std::mem::replace(&mut open[i], false) {
                continue;
            }
            patch += 1;
            let (x, y) = (i % width, i / width);
            let beside = [(x != 0, -1), (x + 1 != width, 1), (y != 0, -(width as isize)), (y + 1 != count / width, width as isize)];
            next.extend(beside.iter().filter(|(inside, _)| *inside).map(|(_, step)| i.strict_add_signed(*step)));
        }
        sizes.push(patch);
    }
    100.0 * largest(sizes.into_iter().map(f64::from)) / count as f64
}

/// The share of the picture whose pixels satisfy this, %.
pub fn area(picture: &Picture, belongs: impl Fn(&[u8; 3]) -> bool) -> f64 {
    100.0 * picture.pixels.iter().filter(|p| belongs(p)).count() as f64 / picture.pixels.len() as f64
}

const STEEL: [MaterialId; 7] = [
    MaterialId::PaintedSteel,
    MaterialId::BareSteel,
    MaterialId::RustySteel,
    MaterialId::ScorchedSteel,
    MaterialId::Galvanized,
    MaterialId::Primer,
    MaterialId::FadedRed,
];

/// The pixels that show nothing but steel which faces the fire and is lit by it, between these distances from it in
/// meters. Looked at are the pixels in which the middle of a flat piece of such steel lies.
pub fn lit_steel(solids: &[Facet], lens: &Lens, fire: [DVec3; 2], distance: [f64; 2]) -> Vec<usize> {
    let nearest = |place: DVec3| {
        let along = fire[1] - fire[0];
        fire[0] + along * ((place - fire[0]).dot(along) / along.length_squared()).clamp(0.0, 1.0) // not a limit: a line of fire has two ends
    };
    let faces = |facet: &Facet, place: DVec3| {
        let to_fire = nearest(place) - place;
        let far = to_fire.length();
        // not a limit: chooses the steel that faces the fire, by less than 60 degrees, at the distance that was asked for
        let turned = facet.front().dot(to_fire) > 0.5 * far && (distance[0]..=distance[1]).contains(&far);
        turned && STEEL.iter().any(|steel| *steel as u32 == facet.material)
    };
    let is_lit = |(facet, place): (&Facet, DVec3)| {
        let is_front = facet.front().dot(lens.eye - place) > 0.0; // not a limit: the side that is seen
        is_front && faces(facet, place) && !blocked(solids, place + facet.front() * 0.01, nearest(place))
    };
    let pixels: BTreeSet<usize> =
        solids.iter().filter(|facet| faces(facet, facet.middle())).filter_map(|facet| Some(lens.number(lens.pixel(facet.middle())?))).collect();
    let shows_it = |pixel: &usize| lens.rays(*pixel).iter().all(|ray| first_in_sight(solids, lens.eye, *ray).is_some_and(is_lit));
    pixels.into_iter().filter(shows_it).collect()
}
