//! CON-04: how closely the triangles follow the shape at each level.

use conformance_register::{largest, report, smallest};
use conformance_stand_console::articles::{DESIGNS, Engine, TANKS, X, part, pipe, solid, wall};
use conformance_stand_console::dice::Dice;
use conformance_stand_console::outline::{Outline, unit};
use conformance_stand_console::prints::by_hand;
use conformance_stand_console::skin::{Closed, NOT_BUILT, Skin};
use helio_math::DVec3;
use helio_shape::Mesh;
use helio_shape::article::{Level, Piece, Profile, ShapeDef, build_mesh};

/// From fine to coarse.
pub const LEVELS: [Level; 5] = [Level::Touch, Level::Near, Level::Middle, Level::Far, Level::Farthest];
/// So many points of each surface are looked for on the triangles.
const LOOKED_FOR: usize = 60;

/// Everything whose surface a document describes, of any size between these two. No wall is thicker than the bend at a throat is
/// wide: its outer side would begin farther out there, and `Outline` doesn't know where.
fn pieces(seed: u64, small: f64, large: f64) -> Vec<Piece> {
    let mut dice = Dice::new(seed);
    let mut profiles = Vec::new();
    for aspect in [0.5, std::f64::consts::FRAC_1_SQRT_2, 1.0] {
        profiles.push(Profile::Dome { diameter: dice.size(small, large), aspect });
    }
    profiles.push(Profile::Cylinder { diameter: dice.size(small, large), length: dice.size(small, large) });
    profiles.push(Profile::Cone { from: dice.size(small, large), to: dice.size(small, large), length: dice.size(small, large) });
    // From the shortest bell to a long one, and with and without a parabola. PRP-M4 gives the angles for some area ratios, and
    // two of these lie between them.
    for (area_ratio, bell) in [(1.5_f64, 0.6), (4.0, 0.8), (6.0, 0.8), (15.0, 0.8), (60.0, 1.0)] {
        let is_between = area_ratio == 6.0 || area_ratio == 15.0; // not a limit: which of them are looked at in a large size
        let exit = if is_between { large * dice.between(0.7, 1.0) } else { dice.size(small, large) };
        profiles.push(Profile::Bell { throat: exit / area_ratio.sqrt(), exit, length_percent: 100.0 * bell });
    }
    let engine = Engine { throat: dice.size(small, large / 2.0), contraction: dice.between(1.3, 5.0), ..DESIGNS[0] };
    profiles.push(Profile::Chamber { length: engine.chamber_length() + engine.throat, throat: engine.throat, contraction: engine.contraction });
    let r = dice.size(small, large) / 2.0;
    profiles.push(Profile::Points(vec![[0.0, r], [0.6 * r, 1.4 * r], [1.5 * r, 1.4 * r], [2.2 * r, 0.7 * r]]));
    let mut all = Vec::new();
    for profile in profiles {
        let place = |dice: &mut Dice| dice.between(-1.0, 1.0);
        let at = DVec3::new(place(&mut dice), place(&mut dice), place(&mut dice));
        let axis = *dice.one_of(&[X, -X, unit(DVec3::new(0.3, -0.5, 0.8))]);
        let thickest = match profile {
            Profile::Bell { throat, .. } | Profile::Chamber { throat, .. } => throat / 12.0,
            _ => small / 10.0,
        };
        let thickness = dice.size(thickest / 20.0, thickest);
        let offset = *dice.one_of(&[0.0, thickness]);
        all.push(Piece { offset, ..wall("wall", profile.clone(), thickness, at, axis) });
        all.push(solid("solid", profile, at, axis));
    }
    let size = dice.size(small, small * 1.5);
    let path = |points: &[[f64; 3]]| points.iter().map(|point| DVec3::from(*point) * size).collect();
    let bent = path(&[[0.0, 0.0, 0.0], [9.0, 0.0, 0.0], [9.0, 7.0, 0.0], [15.0, 12.0, 6.0]]);
    let straight = path(&[[0.0, 1.0, 2.0], [-4.0, 4.0, 5.0]]);
    for (pipe, at) in [
        (pipe("pipe", size, Some(size / 50.0), 1.5 * size, bent), DVec3::new(-0.4, 0.9, 0.7)),
        (pipe("rod", size, None, size, straight), DVec3::new(0.8, -0.3, 0.5)),
    ] {
        all.push(Piece { at, ..pipe });
    }
    all
}

struct Measured {
    /// The largest distance between the triangles and the surface, looked at from both sides.
    apart: f64,
    /// The fewest sides of anything round.
    sides: f64,
}

/// At one level. What is smaller than `small` may be left out there.
fn measured(level: Level, small: f64, large: f64) -> Measured {
    let (mut apart, mut sides) = (Vec::new(), Vec::new());
    let mut dice = Dice::new(level as u64);
    for piece in pieces(level as u64 + 20, small, large) {
        let outline = Outline::of(&piece);
        let skin = Skin::of(&build_mesh(&part(vec![piece.clone()]), level).expect("such a piece can exist"));
        apart.extend(skin.samples().into_iter().map(|point| outline.distance(point)));
        let points = (0..LOOKED_FOR).map(|_| outline.point(dice.share(), dice.share(), dice.share()));
        apart.extend(points.map(|point| skin.distance(point)));
        for (middle, axis) in outline.cuts() {
            let rings = skin.cut(middle, axis);
            let round: Vec<f64> = rings.iter().filter(|ring| ring.is_around()).map(|ring| ring.sides() as f64).collect();
            sides.push(smallest(round));
        }
    }
    Measured { apart: largest(apart), sides: smallest(sides) }
}

#[test]
fn within_reach() {
    let measured = measured(Level::Touch, 0.02, 1.5);
    report("CON-04", "touch: largest distance between triangles and surface", measured.apart);
    report("CON-04", "touch: fewest sides of something round", measured.sides);
}

/// The Bench offers a tank of this width.
#[test]
fn ten_meters_wide_within_reach() {
    let piece = wall("wall", Profile::Cylinder { diameter: 10.0, length: 12.0 }, 0.002, DVec3::ZERO, X);
    let outline = Outline::of(&piece);
    let skin = Skin::of(&build_mesh(&part(vec![piece]), Level::Touch).expect("such a wall can exist"));
    let apart = largest(skin.samples().into_iter().map(|point| outline.distance(point)));
    report("CON-04", "touch, a cylinder 10 m wide: largest distance from the triangles to the surface", apart);
}

#[test]
fn near() {
    let measured = measured(Level::Near, 0.02, 3.0);
    report("CON-04", "near: largest distance between triangles and surface", measured.apart);
    report("CON-04", "near: fewest sides of something round", measured.sides);
}

#[test]
fn at_middle_distance() {
    let measured = measured(Level::Middle, 0.4, 10.0);
    report("CON-04", "middle: largest distance between triangles and surface", measured.apart);
    report("CON-04", "middle: fewest sides of something round", measured.sides);
}

#[test]
fn far() {
    let measured = measured(Level::Far, 2.5, 12.0);
    report("CON-04", "far: largest distance between triangles and surface", measured.apart);
    report("CON-04", "far: fewest sides of something round", measured.sides);
}

/// How often a coarser level has more triangles than the finer one before it.
pub fn rises(parts: impl IntoIterator<Item = ShapeDef>) -> f64 {
    let mut rises = 0;
    for part in parts {
        let counts = LEVELS.map(|level| build_mesh(&part, level).expect("such a part can exist").triangles());
        rises += counts.windows(2).filter(|two| two[1] > two[0]).count(); // not a limit: whether there are more of them
    }
    rises as f64
}

#[test]
fn never_more_triangles_at_a_coarser_level() {
    let sizes = [(0.003, 0.02), (0.02, 0.3), (0.3, 3.0), (3.0, 10.0)];
    let single = sizes.into_iter().zip(50..).flat_map(|((small, large), seed)| pieces(seed, small, large)).map(|piece| part(vec![piece]));
    let whole = DESIGNS.iter().map(Engine::hot_wall).chain(TANKS.iter().map(|tank| tank.skin()));
    report("CON-04", "steps to a coarser level that bring more triangles", rises(single.chain(whole)));
}

/// "Shell of about 200 triangles per Article" (docs/tech/06, section 2).
#[test]
fn few_are_left_at_the_farthest_level() {
    let by_hand = DESIGNS.iter().map(Engine::hot_wall).chain(TANKS.iter().map(|tank| tank.skin()));
    let count = |shape: ShapeDef| build_mesh(&shape, Level::Farthest).map_or(f64::NAN, |mesh| mesh.triangles() as f64);
    report("CON-04", "farthest: most triangles of an engine or a tank by hand", largest(by_hand.map(count)));
}

/// The two finest levels omit nothing. Five small cylinders stand beside a large one, each far from the others, so that each is
/// a body of its own.
#[test]
fn small_pieces_stay_at_the_two_finest_levels() {
    let one = |n: u32, size: f64| solid("piece", Profile::Cylinder { diameter: size, length: size }, DVec3::new(0.0, 2.0 * f64::from(n), 0.0), X);
    let shape = part([1.0, 0.08, 0.03, 0.01, 0.005, 0.002].into_iter().zip(0..).map(|(size, n)| one(n, size)).collect());
    let missing = [Level::Touch, Level::Near].map(|level| {
        let skin = Skin::of(&build_mesh(&shape, level).expect("such a part can exist"));
        let is_there = |piece: &&Piece| skin.points.iter().any(|point| (*point - piece.at).length() < 1.0); // not a limit: the others are farther away
        shape.pieces.len() - shape.pieces.iter().filter(is_there).count()
    });
    report("CON-04", "small pieces beside a large one that the two finest levels leave out", missing.iter().sum::<usize>() as f64);
}

/// The list of CON-01, which also has what no part of the Stand's two families is made of. `CON-03` proper is in
/// `conformance/stand-console-extremes`.
#[test]
fn what_is_closed() {
    let mut normals = Normals::default();
    let mut all: Vec<Closed> = Vec::new();
    for (_, shape) in by_hand() {
        for level in LEVELS {
            let mesh = build_mesh(&shape, level);
            mesh.iter().for_each(|mesh| normals.add(mesh)); // not a limit: what isn't built counts as open below
            all.push(mesh.map_or(NOT_BUILT, |mesh| Skin::of(&mesh).closed()));
        }
    }
    report("CON-03", "shapes by hand: open edges at all five levels", all.iter().map(|closed| closed.open_edges).sum());
    report("CON-03", "shapes by hand: how far paint lies before the triangles that it is on", largest(all.iter().map(|closed| closed.before)));
    report("CON-03", "shapes by hand: how far paint lies behind the triangles that it is on", largest(all.iter().map(|closed| closed.behind)));
    report("CON-04", "shapes by hand: how far the length of a normal is from 1", normals.length);
    report("CON-04", "shapes by hand: corners whose normal points behind their triangle", normals.behind as f64);
}

/// The renderer lights a triangle by the normals at its corners.
#[derive(Default)]
struct Normals {
    length: f64,
    behind: usize,
}

impl Normals {
    fn add(&mut self, mesh: &Mesh) {
        let lengths = mesh.vertices.iter().map(|vertex| (DVec3::from(vertex.normal.map(f64::from)).length() - 1.0).abs());
        self.length = largest(lengths.chain([self.length]));
        for corners in mesh.indices.chunks(3) {
            let corners = [0, 1, 2].map(|i| mesh.vertices[corners[i] as usize]);
            let [a, b, c] = corners.map(|corner| DVec3::from(corner.position.map(f64::from)));
            let faces = (b - a).cross(c - a);
            self.behind += corners.iter().filter(|corner| DVec3::from(corner.normal.map(f64::from)).dot(faces) < 0.0).count(); // not a limit: on which side a normal points
        }
    }
}
