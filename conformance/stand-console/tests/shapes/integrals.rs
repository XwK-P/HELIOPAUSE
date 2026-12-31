//! CON-02: what physics needs of a wall, against formulas.

use conformance_register::{largest, report};
use conformance_stand_console::articles::{X, part, wall};
use conformance_stand_console::dice::Dice;
use conformance_stand_console::outline::{sides, unit};
use conformance_stand_console::prints::by_hand;
use conformance_stand_console::skin::Skin;
use conformance_stand_console::solid::{Wall, cut, holds};
use helio_math::DVec3;
use helio_shape::article::{Element, Level, Piece, Primitive, Profile, build_mesh, build_physical};

/// So many of each kind, of any size and thickness, at any place and in any direction.
const EACH: usize = 40;

/// The largest error of each kind of number, as a share of what is right.
#[derive(Default)]
struct Errors {
    volume: Vec<f64>,
    areas: Vec<f64>,
    moments: Vec<f64>,
    filling: Vec<f64>,
    cuts: Vec<f64>,
}

fn share(is: f64, should: f64, of: f64) -> f64 {
    ((is - should) / of).abs()
}

/// Both ways to the right number, so that an error of either shows.
fn compare(errors: &mut Errors, element: &Element, piece: &Piece, profile: &Profile, [from, to]: [f64; 2]) {
    let right = Wall::of(profile, from, to);
    let [volume, outside, inside] = Wall::by_formula(profile, from, to).expect("this profile has formulas");
    for [volume, outside, inside] in [[right.volume, right.outside, right.inside], [volume, outside, inside]] {
        errors.volume.extend([share(element.wall_volume, volume, volume), share(element.mass, volume * piece.density, volume * piece.density)]);
        errors.areas.extend([share(element.outer_area, outside, outside), share(element.inner_area, inside, inside)]);
    }
    let axis = unit(piece.axis);
    let size = right.middle.abs() + (right.second[1] / right.volume).sqrt();
    errors.moments.push((element.center - (piece.at + axis * right.middle)).length() / size);
    let [along, across] = right.second;
    let should = tensor(axis, along, across);
    let greatest = largest(right.second);
    errors.moments.extend((0..6).map(|i| share(element.second_moments[i], should[i], greatest)));
}

/// xx, yy, zz, xy, xz, yz of something round about an axis.
fn tensor(axis: DVec3, along: f64, across: f64) -> [f64; 6] {
    let a = axis.to_array();
    [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)].map(|(i, j)| (along - across) * a[i] * a[j] + if i == j { across } else { 0.0 })
}

/// What fits in up to each height, where the part stands with the axis of the piece straight up or straight down.
fn filling(errors: &mut Errors, element: &Element, piece: &Piece, profile: &Profile, length: f64) {
    let all = holds(profile, 0.0, length);
    let is_up = piece.axis == X;
    for &(height, volume, middle) in &element.fill {
        let far = if is_up { height - piece.at.x } else { piece.at.x - height };
        // Turned around, the liquid lies at the far end.
        let [below, along] = if is_up {
            holds(profile, 0.0, far)
        } else {
            let above = holds(profile, 0.0, far);
            let below = all[0] - above[0];
            [below, (all[0] * all[1] - if far == 0.0 { 0.0 } else { above[0] * above[1] }) / below] // not a limit: nothing is above a full one
        };
        errors.filling.push(share(volume, below, all[0]));
        let is_empty = below.abs() < 1e-6 * all[0]; // not a limit: the middle of nothing is anywhere
        if !is_empty {
            errors.filling.push((middle - (piece.at + piece.axis * along)).length() / length);
        }
    }
    // Each height lies above the one before it, the last one is the full one, and there are others.
    let rises = element.fill.windows(2).all(|two| two[1].0 > two[0].0); // not a limit: whether the heights are in order
    errors.filling.push(if rises { 0.0 } else { f64::NAN });
    errors.filling.push(element.fill.last().map_or(f64::NAN, |(_, volume, _)| share(*volume, all[0], all[0])));
    let is_between = element.fill.iter().any(|(_, volume, _)| (0.01..0.99).contains(&(volume / all[0]))); // not a limit: which heights are neither empty nor full
    errors.filling.push(if is_between { 0.0 } else { f64::NAN });
}

fn random_thickness(dice: &mut Dice) -> f64 {
    dice.size(0.0004, 0.05)
}

fn measured(seed: u64, of: impl Fn(&mut Dice) -> Profile) -> Errors {
    let mut errors = Errors::default();
    let mut dice = Dice::new(seed);
    for n in 0..EACH {
        let profile = of(&mut dice);
        let thickness = random_thickness(&mut dice);
        let place = |dice: &mut Dice| dice.between(-3.0, 3.0);
        let at = DVec3::new(place(&mut dice), place(&mut dice), place(&mut dice));
        // Every other one stands upright, up or down, so that it can be filled and cut.
        let upright = [None, Some(X), None, Some(-X)][n % 4];
        let axis = upright.unwrap_or_else(|| unit(DVec3::new(place(&mut dice), place(&mut dice), place(&mut dice))));
        // Every third one lies outside its profile, as the outer wall of an engine does.
        let offset = if n % 3 == 2 { dice.size(0.001, 0.02) } else { 0.0 };
        let piece = Piece { offset, ..wall("wall", profile.clone(), thickness, at, axis) };
        let physical = build_physical(&part(vec![piece.clone()])).expect("such a wall can exist");
        let [element] = &physical.elements[..] else { panic!("one piece gives one element, and here are {}", physical.elements.len()) };
        compare(&mut errors, element, &piece, &profile, [offset, offset + thickness]);
        if upright.is_some() && n % 3 != 2 {
            filling(&mut errors, element, &piece, &profile, conformance_stand_console::contour::length(&profile));
        }
        if upright.is_some() {
            let mut seen = 0;
            for station in &physical.stations {
                let along = (station.along - at.x) * axis.x;
                // Its wall is thicker than its profile is long, by no more than this at either end.
                let beyond = offset + thickness;
                let is_off = !(-beyond..=conformance_stand_console::contour::length(&profile) + beyond).contains(&along); // not a limit: whether the part is there at all
                errors.cuts.push(if is_off { f64::NAN } else { 0.0 });
                let Some([inside, outside]) = cut(&profile, offset, offset + thickness, along) else { continue };
                seen += 1;
                let area = std::f64::consts::PI * (outside * outside - inside * inside);
                let second = area * (outside * outside + inside * inside) / 4.0;
                errors.cuts.extend([share(station.section, area, area), share(station.thickness, thickness, thickness)]);
                errors.cuts.extend(station.second_moments.map(|is| share(is, second, second)));
            }
            errors.cuts.push(if seen == 0 { f64::NAN } else { 0.0 });
        }
    }
    errors
}

#[test]
fn a_cylinder() {
    let of = |dice: &mut Dice| Profile::Cylinder { diameter: dice.size(0.05, 10.0), length: dice.size(0.05, 50.0) };
    let errors = measured(1, of);
    report("CON-02", "cylinder: largest error of volume and mass, as a share", largest(errors.volume));
    report("CON-02", "cylinder: largest error of an area, as a share", largest(errors.areas));
    report("CON-02", "cylinder: largest error of the middle and the second moments, as a share", largest(errors.moments));
    report("CON-02", "cylinder: largest error of what it holds up to a height, as a share", largest(errors.filling));
    report("CON-02", "cylinder: largest error of a cut, as a share", largest(errors.cuts));
}

#[test]
fn a_cone() {
    let of = |dice: &mut Dice| Profile::Cone { from: dice.size(0.1, 5.0), to: dice.size(0.1, 5.0), length: dice.size(0.1, 20.0) };
    let errors = measured(2, of);
    report("CON-02", "cone: largest error of volume and mass, as a share", largest(errors.volume));
    report("CON-02", "cone: largest error of an area, as a share", largest(errors.areas));
    report("CON-02", "cone: largest error of the middle and the second moments, as a share", largest(errors.moments));
    report("CON-02", "cone: largest error of what it holds up to a height, as a share", largest(errors.filling));
    report("CON-02", "cone: largest error of a cut, as a share", largest(errors.cuts));
}

#[test]
fn half_a_sphere() {
    let errors = measured(3, |dice| Profile::Dome { diameter: dice.size(0.1, 10.0), aspect: 1.0 });
    report("CON-02", "half a sphere: largest error of volume and mass, as a share", largest(errors.volume));
    report("CON-02", "half a sphere: largest error of an area, as a share", largest(errors.areas));
    report("CON-02", "half a sphere: largest error of the middle and the second moments, as a share", largest(errors.moments));
    report("CON-02", "half a sphere: largest error of what it holds up to a height, as a share", largest(errors.filling));
    report("CON-02", "half a sphere: largest error of a cut, as a share", largest(errors.cuts));
}

#[test]
fn a_dome_half_as_deep_as_wide() {
    let errors = measured(4, |dice| Profile::Dome { diameter: dice.size(0.1, 10.0), aspect: 0.5 });
    report("CON-02", "2:1 dome: largest error of volume and mass, as a share", largest(errors.volume));
    report("CON-02", "2:1 dome: largest error of an area, as a share", largest(errors.areas));
    report("CON-02", "2:1 dome: largest error of the middle and the second moments, as a share", largest(errors.moments));
    report("CON-02", "2:1 dome: largest error of what it holds up to a height, as a share", largest(errors.filling));
    report("CON-02", "2:1 dome: largest error of a cut, as a share", largest(errors.cuts));
}

/// Two halves make a sphere, wherever and however it lies. Each knows only its own middle.
#[test]
fn a_sphere() {
    let mut dice = Dice::new(5);
    let mut errors = Vec::new();
    for _ in 0..EACH {
        let (radius, thickness) = (dice.size(0.05, 5.0), random_thickness(&mut dice));
        let axis = unit(DVec3::new(dice.between(-1.0, 1.0), dice.between(-1.0, 1.0), dice.between(-1.0, 1.0)));
        let at = sides(axis).0 * dice.between(-3.0, 3.0);
        let half = |axis: DVec3| wall("half", Profile::Dome { diameter: 2.0 * radius, aspect: 1.0 }, thickness, at, axis);
        let physical = build_physical(&part(vec![half(axis), half(-axis)])).expect("such a wall can exist");
        let [one, other] = &physical.elements[..] else { panic!("two pieces give two elements, and here are {}", physical.elements.len()) };
        let volume = 4.0 / 3.0 * std::f64::consts::PI * ((radius + thickness).powi(3) - radius.powi(3));
        let second = 4.0 / 15.0 * std::f64::consts::PI * ((radius + thickness).powi(5) - radius.powi(5));
        errors.push(share(one.wall_volume + other.wall_volume, volume, volume));
        errors.push((one.center * one.wall_volume + other.center * other.wall_volume - at * volume).length() / (volume * radius));
        let about_the_middle = |half: &Element| {
            let [x, y, z] = (half.center - at).to_array();
            let far = [x * x, y * y, z * z, x * y, x * z, y * z];
            [0, 1, 2, 3, 4, 5].map(|i| half.second_moments[i] + half.wall_volume * far[i])
        };
        let (one, other) = (about_the_middle(one), about_the_middle(other));
        errors.extend((0..6).map(|i| share(one[i] + other[i], if i < 3 { second } else { 0.0 }, second))); // not a limit: which of the six are squares
    }
    report("CON-02", "sphere of two halves: largest error of volume, middle and second moments, as a share", largest(errors));
}

/// Two cylinders beside each other, as the parts of an engine stand. A cut through both has the area of both, and moments
/// about the middle of both that differ along y and z. How thick it says that they are is left out, because each is.
#[test]
fn a_cut_through_two() {
    let mut dice = Dice::new(7);
    let mut errors = Vec::new();
    for _ in 0..EACH {
        let mut one = |y: f64| {
            let (diameter, thickness) = (dice.size(0.1, 1.0), dice.size(0.001, 0.05));
            let piece = wall("wall", Profile::Cylinder { diameter, length: 3.0 }, thickness, DVec3::new(0.0, y, 0.0), X);
            let (inside, outside) = (diameter / 2.0, diameter / 2.0 + thickness);
            let area = std::f64::consts::PI * (outside * outside - inside * inside);
            (piece, area, area * (outside * outside + inside * inside) / 4.0)
        };
        let ((left, a, i), (right, b, j)) = (one(-0.7), one(0.9));
        let physical = build_physical(&part(vec![left, right])).expect("such a part can exist");
        let should = [i + j + 1.6 * 1.6 * a * b / (a + b), i + j];
        for station in &physical.stations {
            errors.push(share(station.section, a + b, a + b));
            errors.extend([0, 1].map(|n| share(station.second_moments[n], should[n], should[n])));
        }
        errors.push(if physical.stations.is_empty() { f64::NAN } else { 0.0 });
    }
    report("CON-02", "two cylinders side by side: largest error of a cut, as a share", largest(errors));
}

/// Of whatever stands between closed triangles: its volume, its middle and its second moments about a point.
fn between_triangles(skin: &Skin, about: DVec3) -> (f64, DVec3, [f64; 6]) {
    let (mut volume, mut middle, mut second) = (0.0, DVec3::ZERO, [0.0; 6]);
    let products = |p: DVec3| [p.x * p.x, p.y * p.y, p.z * p.z, p.x * p.y, p.x * p.z, p.y * p.z];
    for corners in &skin.triangles {
        // The tetrahedron from the point to the triangle, which counts less than nothing if the triangle faces the point.
        let [a, b, c] = corners.map(|corner| skin.points[corner] - about);
        let (part, sum) = (a.dot(b.cross(c)) / 6.0, a + b + c);
        volume += part;
        middle += sum * (part / 4.0);
        let all = [a, b, c, sum].map(products);
        second.iter_mut().enumerate().for_each(|(i, second)| *second += part / 20.0 * all.iter().map(|one| one[i]).sum::<f64>());
    }
    (volume, middle * (1.0 / volume), second)
}

/// Physics and picture of the same piece, for all the forms whose surface a document describes. The triangles of the finest
/// level lie at most 0.1 mm beside it, so this is rough, and it sees whatever the formulas of four shapes don't reach.
#[test]
fn as_large_as_it_is_drawn() {
    let (mut volumes, mut middles, mut moments) = (Vec::new(), Vec::new(), Vec::new());
    let is_described = |piece: &Piece| matches!(piece.primitive, Primitive::Shell(_) | Primitive::Solid(_) | Primitive::Pipe { .. });
    for (_, shape) in by_hand().into_iter().filter(|(_, shape)| shape.pieces.len() == 1 && is_described(&shape.pieces[0])) {
        let physical = build_physical(&shape).expect("such a piece can exist");
        let element = &physical.elements[0];
        let skin = Skin::of(&build_mesh(&shape, Level::Touch).expect("such a piece can exist"));
        let (volume, middle, second) = between_triangles(&skin, element.center);
        volumes.push(share(element.wall_volume, volume, volume));
        middles.push(middle.length() / skin.size().length());
        let greatest = largest(second);
        moments.extend((0..6).map(|i| share(element.second_moments[i], second[i], greatest)));
    }
    report("CON-02", "112 pieces by hand: largest difference between the volume and that of the triangles, as a share", largest(volumes));
    report("CON-02", "112 pieces by hand: how far the middle lies from that of the triangles, as a share of the size", largest(middles));
    report("CON-02", "112 pieces by hand: largest difference between a second moment and that of the triangles, as a share", largest(moments));
}

/// `dry_mass` is the mass, and the shape only says how it is spread (docs/tech/06, section 2).
#[test]
fn a_mass_that_is_given() {
    let mut dice = Dice::new(6);
    let (mut errors, mut known) = (Vec::new(), 0);
    for _ in 0..EACH {
        let long = dice.size(0.1, 5.0);
        let profile = |dice: &mut Dice| Profile::Cylinder { diameter: dice.size(0.1, 2.0), length: long };
        let pieces: Vec<Piece> = (0..5)
            .map(|n| {
                let at = DVec3::new(10.0 * f64::from(n), 0.0, 0.0);
                let material = (*dice.one_of(&["steel-304l", "al-2219", "nickel"])).into();
                Piece { density: dice.size(100.0, 9000.0), material, ..wall(&format!("piece {n}"), profile(&mut dice), random_thickness(&mut dice), at, X) }
            })
            .collect();
        let mass = dice.size(1.0, 5000.0);
        let free = build_physical(&part(pieces.clone())).expect("such a part can exist");
        let given = build_physical(&helio_shape::article::ShapeDef { mass: Some(mass), ..part(pieces.clone()) }).expect("such a part can exist");
        let whole: f64 = free.elements.iter().map(|element| element.mass).sum();
        let pairs = free.elements.iter().zip(&given.elements);
        errors.extend(pairs.map(|(free, given)| share(given.mass, free.mass * mass / whole, mass)));
        errors.push(if given.elements.len() == 5 { 0.0 } else { f64::NAN });
        let bears = |(piece, element): &(&Piece, &Element)| (&piece.name, &piece.material) == (&element.name, &element.material);
        known += pieces.iter().zip(&given.elements).filter(bears).count();
    }
    report("CON-02", "largest error of a share of a mass that is given, as a share of it", largest(errors));
    report("CON-02", "elements that don't bear the name and the material of their piece", (5 * EACH).abs_diff(known) as f64);
}
