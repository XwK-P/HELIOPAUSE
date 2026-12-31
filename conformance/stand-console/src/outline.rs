//! Where the surface of a piece lies by its definition, and how far a point is from it.

use conformance_register::{largest, smallest};
use helio_math::DVec3;
use helio_shape::article::{Piece, Primitive, Profile};

use crate::contour::{Point, Stretch, stretches};

/// Into so many parts a curve is cut to find its nearest one, and so often that is halved then.
const CUTS: usize = 48;
const HALVED: usize = 40;
/// A rounded corner between two stretches is so many straight lines, which lie within 0.1 µm of it.
const ROUND: usize = 32;

/// A line in the half-plane through the axis that the surface is turned from.
struct Trace {
    of: Curve,
    /// The surface is there in any case. Around a corner it may be round or go on straight, and it is whole both ways.
    sure: bool,
    cut: Vec<Point>,
}

enum Curve {
    /// A stretch of the profile, this far out along its normal.
    Out(Stretch, f64),
    Line(Point, Point),
}

impl Curve {
    fn at(&self, t: f64) -> Point {
        match self {
            Curve::Out(stretch, by) => stretch.out(t, *by),
            Curve::Line(a, b) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
        }
    }
}

fn apart(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Trace {
    fn new(of: Curve, sure: bool) -> Trace {
        let cut = (0..=CUTS).map(|i| of.at(i as f64 / CUTS as f64)).collect();
        Trace { of, sure, cut }
    }

    fn distance(&self, from: Point) -> f64 {
        if let Curve::Line(a, b) = self.of {
            let (along, long) = ([b[0] - a[0], b[1] - a[1]], apart(a, b));
            let share = ((from[0] - a[0]) * along[0] + (from[1] - a[1]) * along[1]) / (long * long);
            // not a limit: the nearest point of a line lies on it
            return apart(self.of.at(share.clamp(0.0, 1.0)), from);
        }
        // not a limit: which of the parts is the nearest
        let near = (0..=CUTS).min_by(|&a, &b| apart(self.cut[a], from).total_cmp(&apart(self.cut[b], from))).unwrap_or(0);
        let mut low = near.saturating_sub(1) as f64 / CUTS as f64;
        let mut high = (near + 1).min(CUTS) as f64 / CUTS as f64; // not a limit: the last part has no next one
        for _ in 0..HALVED {
            let (a, b) = (low + (high - low) * 0.45, low + (high - low) * 0.55);
            let is_left = apart(self.of.at(a), from) < apart(self.of.at(b), from); // not a limit: on which side the nearest point is
            if is_left { high = b } else { low = a }
        }
        apart(self.of.at((low + high) / 2.0), from)
    }
}

/// The surface of a piece.
pub struct Outline {
    at: DVec3,
    axis: DVec3,
    form: Form,
}

enum Form {
    Turned(Vec<Trace>),
    Pipe { along: Vec<Leg>, inside: Option<f64>, outside: f64 },
}

/// A part of the middle line of a pipe.
enum Leg {
    Straight(DVec3, DVec3),
    /// Around a middle, from a point on, in the plane of two directions that are one long and at right angles to each other.
    Bend {
        middle: DVec3,
        first: DVec3,
        second: DVec3,
        radius: f64,
        until: f64,
    },
}

fn turned(profile: &[Stretch], from: f64, to: f64) -> Vec<Trace> {
    let mut all = Vec::new();
    for by in [from, to] {
        all.extend(profile.iter().map(|stretch| Trace::new(Curve::Out(*stretch, by), true)));
        for two in profile.windows(2) {
            all.extend(corner(two[0], two[1], by));
        }
    }
    let (first, last) = (profile[0], profile[profile.len() - 1]);
    let ends = [first.out(0.0, from), first.out(0.0, to), last.out(1.0, from), last.out(1.0, to)];
    // not a limit: a dome's top has no end, because its cut lies on the axis
    let cuts = ends.chunks(2).filter(|cut| cut.iter().any(|at| at[1] > 1e-9));
    all.extend(cuts.map(|cut| Trace::new(Curve::Line(cut[0], cut[1]), true)));
    all
}

/// What may fill the gap outside a corner of the profile: a round one everywhere as thick as the wall, or two straight ones.
fn corner(before: Stretch, after: Stretch, by: f64) -> Vec<Trace> {
    let (at, a, b) = (before.at(1.0), before.outward(1.0), after.outward(0.0));
    let turn = (a[1] * b[0] - a[0] * b[1]).atan2(a[0] * b[0] + a[1] * b[1]);
    let opens = turn * by > 1e-9; // not a limit: whether the two walls gape here at all
    if !opens {
        return Vec::new();
    }
    let place = |share: f64, far: f64| {
        let (sin, cos) = (turn * share).sin_cos();
        [at[0] + far * (a[0] * cos + a[1] * sin), at[1] + far * (a[1] * cos - a[0] * sin)]
    };
    let tip = place(0.5, by / (turn / 2.0).cos());
    let round = (0..ROUND).map(|i| [i, i + 1].map(|n| place(n as f64 / ROUND as f64, by)));
    let straight = [[place(0.0, by), tip], [tip, place(1.0, by)]];
    round.chain(straight).map(|[from, to]| Trace::new(Curve::Line(from, to), false)).collect()
}

/// The middle line of a pipe: straight between its points, and round where it turns, with `bend` as the radius of the middle.
fn legs(path: &[DVec3], bend: f64) -> Vec<Leg> {
    let mut all = Vec::new();
    let mut from = path[0];
    for three in path.windows(3) {
        let (before, after) = (unit(three[1] - three[0]), unit(three[2] - three[1]));
        let until = before.cross(after).length().atan2(before.dot(after));
        let cut = bend * (until / 2.0).tan();
        let (start, end) = (three[1] - before * cut, three[1] + after * cut);
        let inward = unit(after - before * before.dot(after));
        all.push(Leg::Straight(from, start));
        all.push(Leg::Bend { middle: start + inward * bend, first: -inward, second: before, radius: bend, until });
        from = end;
    }
    all.push(Leg::Straight(from, path[path.len() - 1]));
    all
}

impl Leg {
    /// The point beside it, by its share of the leg, and how far that is. Nothing if the point lies before or behind the leg.
    fn beside(&self, from: DVec3) -> Option<f64> {
        let on = |share: f64| (0.0..=1.0).contains(&share); // not a limit: whether the point is beside this leg
        match self {
            Leg::Straight(a, b) => {
                let along = *b - *a;
                let share = (from - *a).dot(along) / along.dot(along);
                on(share).then(|| (*a + along * share - from).length())
            }
            Leg::Bend { middle, first, second, radius, until } => {
                let away = from - *middle;
                let angle = away.dot(*second).atan2(away.dot(*first));
                let place = *middle + (*first * angle.cos() + *second * angle.sin()) * *radius;
                on(angle / until).then(|| (place - from).length())
            }
        }
    }

    fn at(&self, share: f64) -> (DVec3, DVec3) {
        match self {
            Leg::Straight(a, b) => (*a + (*b - *a) * share, unit(*b - *a)),
            Leg::Bend { middle, first, second, radius, until } => {
                let (sin, cos) = (until * share).sin_cos();
                (*middle + (*first * cos + *second * sin) * *radius, *second * cos - *first * sin)
            }
        }
    }
}

/// How far a point of the half-plane is from a profile itself.
pub fn from_profile(profile: &Profile) -> impl Fn(Point) -> f64 + use<> {
    let traces: Vec<Trace> = stretches(profile).into_iter().map(|stretch| Trace::new(Curve::Out(stretch, 0.0), true)).collect();
    move |point| smallest(traces.iter().map(|trace| trace.distance(point)))
}

/// The same direction, one long.
pub fn unit(v: DVec3) -> DVec3 {
    v * (1.0 / v.length())
}

/// Two directions at right angles to a third.
pub fn sides(axis: DVec3) -> (DVec3, DVec3) {
    let other = if axis.x.abs() < 0.6 { DVec3::new(1.0, 0.0, 0.0) } else { DVec3::new(0.0, 1.0, 0.0) }; // not a limit: any other direction will do
    let first = unit(axis.cross(other));
    (first, axis.cross(first))
}

impl Outline {
    /// Of a shell, a solid that is turned around an axis, or a pipe. The others have no surface that a document describes.
    pub fn of(piece: &Piece) -> Outline {
        let form = match &piece.primitive {
            Primitive::Shell(profile) => {
                let thickness = piece.thickness.unwrap_or(f64::NAN);
                Form::Turned(turned(&stretches(profile), piece.offset, piece.offset + thickness))
            }
            Primitive::Solid(profile) => {
                let all = stretches(profile);
                let (first, last) = (all[0].at(0.0), all[all.len() - 1].at(1.0));
                let mut traces: Vec<Trace> = all.iter().map(|stretch| Trace::new(Curve::Out(*stretch, 0.0), true)).collect();
                traces.extend([first, last].iter().filter(|end| end[1] > 1e-9).map(|end| Trace::new(Curve::Line([end[0], 0.0], *end), true))); // not a limit: a point has no flat end
                Form::Turned(traces)
            }
            Primitive::Pipe { diameter, bend, path } => {
                // A pipe with a wall is so wide inside, and one without is a rod.
                let (inside, outside) = match piece.thickness {
                    Some(thickness) => (Some(diameter / 2.0), diameter / 2.0 + thickness),
                    None => (None, diameter / 2.0),
                };
                Form::Pipe { along: legs(path, *bend), inside, outside }
            }
            other => panic!("no document says where the surface of {other:?} lies"),
        };
        Outline { at: piece.at, axis: unit(piece.axis), form }
    }

    /// How far a point is from the surface.
    pub fn distance(&self, point: DVec3) -> f64 {
        let from = point - self.at;
        match &self.form {
            Form::Turned(traces) => {
                let along = from.dot(self.axis);
                let away = (from - self.axis * along).length();
                smallest(traces.iter().map(|trace| trace.distance([along, away])))
            }
            Form::Pipe { along, inside, outside } => {
                let walls = |far: f64| smallest(inside.iter().chain([outside]).map(|radius| (far - radius).abs()));
                let beside = along.iter().filter_map(|leg| leg.beside(from)).map(walls);
                let (start, before) = along[0].at(0.0);
                let (end, behind) = along[along.len() - 1].at(1.0);
                let ends = [(start, before), (end, behind)].map(|(middle, normal)| {
                    let across = from - middle;
                    let along = across.dot(normal);
                    let away = (across - normal * along).length();
                    let inner = inside.unwrap_or(0.0); // not a limit: a rod is full to its middle
                    along.hypot((inner - away).max(away - outside).max(0.0)) // not a limit: over the ring itself only the height counts
                });
                smallest(beside.chain(ends))
            }
        }
    }

    /// Cuts at right angles to the axis, as a point on it and its direction, that show how many sides it has: three through
    /// what is turned, and one through each straight leg of a pipe.
    pub fn cuts(&self) -> Vec<(DVec3, DVec3)> {
        match &self.form {
            Form::Turned(traces) => {
                let ends: Vec<f64> = traces.iter().filter(|trace| trace.sure).flat_map(|trace| [trace.of.at(0.0)[0], trace.of.at(1.0)[0]]).collect();
                let (low, high) = (smallest(ends.iter().copied()), largest(ends));
                [0.21, 0.5, 0.83].map(|share| (self.at + self.axis * (low + (high - low) * share), self.axis)).to_vec()
            }
            Form::Pipe { along, .. } => {
                let straight = along.iter().filter(|leg| matches!(leg, Leg::Straight(..)));
                straight.map(|leg| leg.at(0.37)).map(|(middle, axis)| (self.at + middle, axis)).collect()
            }
        }
    }

    /// A point of the surface that has to be there, by three shares from 0 to 1.
    pub fn point(&self, which: f64, t: f64, around: f64) -> DVec3 {
        let turn = (around * std::f64::consts::TAU).sin_cos();
        match &self.form {
            Form::Turned(traces) => {
                let sure: Vec<&Trace> = traces.iter().filter(|trace| trace.sure).collect();
                let [along, away] = sure[(which * sure.len() as f64) as usize].of.at(0.05 + 0.9 * t);
                let (first, second) = sides(self.axis);
                self.at + self.axis * along + (first * turn.1 + second * turn.0) * away
            }
            Form::Pipe { along, inside, outside } => {
                let walls: Vec<f64> = inside.iter().chain([outside]).copied().collect();
                let place = which * along.len() as f64;
                let (middle, axis) = along[place as usize].at(t);
                let (first, second) = sides(axis);
                let radius = walls[(place.fract() * walls.len() as f64) as usize];
                self.at + middle + (first * turn.1 + second * turn.0) * radius
            }
        }
    }
}
