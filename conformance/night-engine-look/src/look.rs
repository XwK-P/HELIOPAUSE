//! What a camera sees of the stand, in numbers.

use conformance_register::smallest;
use conformance_views::studio::Stage;
use glam::{DMat4, DVec2, DVec3, Vec2};
use helio_render::Camera;
use helio_render::frame::projection;
use helio_shape::{EngineShape, MaterialId, Mesh, StandLayout, build_scene};
use helio_ui::camera::Pose;

/// Weights of red, green and blue in brightness (IEC 61966-2-1).
pub fn luminance(p: &[f32; 4]) -> f64 {
    0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])
}

pub fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let (sum, count) = values.into_iter().fold((0.0, 0.0), |(sum, count), v| (sum + v, count + 1.0));
    sum / count
}

pub fn through(pose: &Pose) -> Camera {
    Camera { position: pose.position, target: pose.target, fov: pose.fov }
}

/// Which place of the scene shows in which pixel.
pub struct Lens {
    to_screen: DMat4,
    to_scene: DMat4,
    size: DVec2,
    pub eye: DVec3,
}

impl Lens {
    pub fn new(camera: &Camera, size: [u32; 2]) -> Lens {
        let size = DVec2::new(f64::from(size[0]), f64::from(size[1]));
        let view = glam::camera::rh::view::look_at_mat4(camera.position.as_vec3(), camera.target.as_vec3(), glam::Vec3::Y).as_dmat4();
        let to_screen = projection(camera.fov, (size.x / size.y) as f32, Vec2::ZERO).as_dmat4() * view;
        Lens { to_screen, to_scene: to_screen.inverse(), size, eye: camera.position }
    }

    /// Where on the picture this place shows, in pixels from its upper left corner. None if it lies outside.
    pub fn pixel(&self, place: DVec3) -> Option<DVec2> {
        let q = self.to_screen * place.extend(1.0);
        let at = (DVec2::new(q.x, -q.y) / q.w * 0.5 + 0.5) * self.size;
        // not a limit: the picture's edges
        (q.w > 0.0 && at.cmpge(DVec2::ZERO).all() && at.cmplt(self.size).all()).then_some(at)
    }

    /// The number of the pixel at this point of the picture.
    pub fn number(&self, at: DVec2) -> usize {
        at.y as usize * self.size.x as usize + at.x as usize
    }

    /// The middle of the pixel with this number.
    fn middle(&self, pixel: usize) -> DVec2 {
        let across = self.size.x as usize;
        DVec2::new((pixel % across) as f64, (pixel / across) as f64) + 0.5
    }

    /// The place at this depth behind a point of the picture.
    fn behind(&self, at: DVec2, depth: f32) -> DVec3 {
        let at = at / self.size * 2.0 - 1.0;
        let p = self.to_scene * glam::DVec4::new(at.x, -at.y, f64::from(depth), 1.0);
        p.truncate() / p.w
    }

    /// The place at this depth in the middle of the pixel with this number.
    pub fn place(&self, pixel: usize, depth: f32) -> DVec3 {
        self.behind(self.middle(pixel), depth)
    }

    /// The direction in which this point of the picture looks.
    fn toward(&self, at: DVec2) -> DVec3 {
        // Close by, where the difference is exact enough. Depth 0 would lie at infinity.
        (self.behind(at, 0.5) - self.eye).normalize()
    }

    /// The direction in which the middle of this pixel looks.
    pub fn ray(&self, pixel: usize) -> DVec3 {
        self.toward(self.middle(pixel))
    }

    /// The directions in which this pixel looks at its middle and close to its corners.
    pub fn rays(&self, pixel: usize) -> [DVec3; 5] {
        [[0.0, 0.0], [-0.45, -0.45], [0.45, -0.45], [-0.45, 0.45], [0.45, 0.45]].map(|off| self.toward(self.middle(pixel) + DVec2::from_array(off)))
    }
}

/// The value of an image between its pixels.
pub fn between(image: &[f64], width: usize, at: DVec2) -> f64 {
    let at = at - 0.5;
    let (low, part) = (at.floor(), at - at.floor()); // not a limit: the pixel, and how far from its middle
    let read = |x: usize, y: usize| image[(low.y as usize + y) * width + low.x as usize + x];
    let row = |y: usize| read(0, y) * (1.0 - part.x) + read(1, y) * part.x;
    row(0) * (1.0 - part.y) + row(1) * part.y
}

/// A flat piece of something solid.
pub struct Facet {
    pub corners: [DVec3; 3],
    pub material: u32,
}

impl Facet {
    pub fn middle(&self) -> DVec3 {
        (self.corners[0] + self.corners[1] + self.corners[2]) / 3.0
    }

    /// Twice its area long, toward its front.
    fn across(&self) -> DVec3 {
        (self.corners[1] - self.corners[0]).cross(self.corners[2] - self.corners[0])
    }

    pub fn front(&self) -> DVec3 {
        self.across().normalize_or_zero()
    }

    pub fn area(&self) -> f64 {
        self.across().length() / 2.0
    }

    /// How far along the line from `from` toward `to` this facet lies, as a share of the way (Möller and Trumbore 1997).
    pub fn crossed(&self, from: DVec3, to: DVec3) -> Option<f64> {
        let (ab, ac, d) = (self.corners[1] - self.corners[0], self.corners[2] - self.corners[0], to - from);
        let p = d.cross(ac);
        let s = (from - self.corners[0]) / ab.dot(p);
        let q = s.cross(ab);
        let (u, v, t) = (s.dot(p), d.dot(q), ac.dot(q));
        // not a limit: the facet's edges
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then_some(t)
    }
}

/// Everything solid that stands at the site.
pub fn solids() -> Vec<Facet> {
    let mesh = build_scene(&StandLayout::default(), &EngineShape::default()).0;
    let place = |i: u32| DVec3::from_array(mesh.vertices[i as usize].position.map(f64::from));
    let facets = mesh.indices.as_chunks::<3>().0.iter();
    facets.map(|t| Facet { corners: t.map(place), material: mesh.vertices[t[0] as usize].material }).collect()
}

/// The first solid thing that a look from here in this direction meets within a kilometer, and where.
pub fn first_in_sight(solids: &[Facet], from: DVec3, ray: DVec3) -> Option<(&Facet, DVec3)> {
    let to = from + ray * 1_000.0;
    let ahead = |facet: &&Facet| facet.crossed(from, to).filter(|share| *share > 1e-6); // not a limit: not behind the eye
    let met = solids.iter().filter_map(|facet| Some((facet, ahead(&facet)?)));
    met.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(facet, share)| (facet, from + (to - from) * share)) // not a limit: the nearest
}

/// Whether anything solid stands between two places.
pub fn blocked(solids: &[Facet], from: DVec3, to: DVec3) -> bool {
    // not a limit: between the two and not at either
    solids.iter().any(|facet| facet.crossed(from, to).is_some_and(|share| (1e-6..1.0).contains(&share)))
}

/// A white card in the scene, 2 m wide and 1.2 m high.
#[derive(Clone, Copy)]
pub struct Card {
    pub place: DVec3,
    /// What it faces.
    pub faces: DVec3,
}

impl Card {
    pub fn stand(&self, scene: &mut Mesh) {
        let front = (self.faces - self.place).normalize();
        let right = DVec3::Y.cross(front).normalize();
        let up = front.cross(right) * 0.6;
        let corners = [-right - up, right - up, right + up, up - right];
        let side = |behind: f64| corners.map(|c| (self.place + c - front * behind).to_array());
        let [a, b, c, d] = side(0.01);
        scene.face(&side(0.0), MaterialId::WhiteCard.of(0));
        scene.face(&[d, c, b, a], MaterialId::WhiteCard.of(0));
    }

    /// Sees nothing but the card, from 2 m on the side that it faces.
    pub fn camera(&self) -> Camera {
        Camera { position: self.place + (self.faces - self.place).normalize() * 2.0, target: self.place, fov: 20f32.to_radians() }
    }
}

/// What the renderer's white card sends back of the light that falls on it: all but 4% evenly to all sides, and of those,
/// which its surface mirrors roughly, a quarter toward a camera straight before it.
const SENT_BACK: f64 = 0.97;

/// The light that falls on the card in the newest frame, lux, if the picture shows nothing else. Each pixel sees another
/// part of the fire, so all are averaged.
pub fn light_on_card(stage: &Stage) -> f64 {
    let inside = stage.renderer.inside();
    let image = stage.read(inside.lit.texture());
    mean(image.iter().map(luminance)) * f64::from(inside.candela) * std::f64::consts::PI / SENT_BACK
}

/// Meters between the places at which the jet's brightness is read along its axis.
const STEP: f64 = 0.01;

/// What an image shows along the axis of the jet, every `STEP` meters from the nozzle's lip to the plate. Each value is
/// the mean of a stretch as long as a pixel or two.
pub fn along_the_jet(image: &[f64], lens: &Lens) -> Vec<f64> {
    let layout = StandLayout::default();
    let length = layout.nozzle_exit[1] - layout.impact[1];
    let lip = DVec3::from_array(layout.nozzle_exit);
    let read = |i: i32| {
        let at = lens.pixel(lip - DVec3::Y * (f64::from(i) * STEP)).expect("the whole jet is in the picture");
        between(image, lens.size.x as usize, at)
    };
    (0..(length / STEP) as i32).map(|i| mean((i - 2..=i + 2).map(read))).collect()
}

/// How bright the jet is along its axis in the newest picture, cd/m². The last pictures are averaged, and there is no
/// glare in it.
pub fn jet(stage: &Stage, lens: &Lens) -> Vec<f64> {
    let inside = stage.renderer.inside();
    let light: Vec<_> = stage.read(inside.averaged.texture()).iter().map(|p| luminance(p) * f64::from(inside.candela)).collect();
    along_the_jet(&light, lens)
}

/// A bright spot of the jet.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// Where it is in what `jet` gave.
    pub place: usize,
    /// Meters below the nozzle's lip.
    pub below: f64,
    /// cd/m²
    pub brightness: f64,
}

/// The bright spots in what `jet` gave, from the top. A spot outshines all within an eighth of a cell above and below it,
/// so the lip's own edge is none. Two of them are one unless it is darker between them by a tenth of the dimmer one, so
/// neither a ripple nor an even stretch makes a spot. Where the light of the strike climbs so steeply that nothing below
/// a spot is darker, that spot doesn't show and isn't found.
pub fn spots(jet: &[f64]) -> Vec<Spot> {
    const REACH: usize = 15;
    let least = |part: &[f64]| smallest(part.iter().copied());
    let mut found: Vec<[usize; 2]> = Vec::new();
    for i in REACH + 1..jet.len() - REACH {
        // not a limit: what a spot is
        if !jet[i - REACH..=i + REACH].iter().all(|other| *other <= jet[i]) {
            continue;
        }
        // Whatever isn't apart from this one is a part of it, or it is a part of the one before.
        let mut from = i;
        let mut is_new = true;
        // not a limit: how far two spots are apart
        while let Some([first, last]) = found.last().copied().filter(|before| least(&jet[before[0]..=i]) > 0.9 * least(&[jet[before[0]], jet[i]])) {
            // not a limit: the brighter one is the spot
            if jet[first] > jet[i] {
                is_new = false;
                break;
            }
            // not a limit: the middle of an even stretch counts
            if jet[last] == jet[i] {
                from = first;
            }
            found.pop();
        }
        if is_new {
            found.push([from, i]);
        }
    }
    let spot = |[first, last]: [usize; 2]| Spot { place: usize::midpoint(first, last), below: (first + last) as f64 / 2.0 * STEP, brightness: jet[first] };
    found.into_iter().map(spot).collect()
}
