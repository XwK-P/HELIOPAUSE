//! ꟻLIP, a measure of the difference a person sees when two pictures take turns on a screen.
//!
//! After Andersson, Nilsson, Akenine-Möller, Oskarsson, Åström and Fairchild, "ꟻLIP: A Difference Evaluator for Alternating
//! Images", 2020, for pictures of ordinary screens. The numbers are theirs. Our one number for a pair of pictures is
//! docs/tech/07's: the average over each window of 32 × 32 pixels, and the worst window.

use std::f64::consts::PI;

use helio_math::{exp, pow, sqrt};

use crate::picture::{Picture, light};

/// Pixels in one degree of view: a 4K screen 0.7 m wide, 0.7 m away.
const PIXELS_PER_DEGREE: f64 = 0.7 * 3840.0 / 0.7 * (PI / 180.0);
const WINDOW: usize = 32;
const STEP: usize = 16;

type Color = [f64; 3];

/// Values from left to right, top to bottom.
struct Plane {
    width: usize,
    values: Vec<Color>,
}

/// One number for how far apart two pictures of the same size are, 0 to 1. Not a number for two sizes.
pub fn worst_window(a: &Picture, b: &Picture) -> f64 {
    if (a.width, a.pixels.len()) != (b.width, b.pixels.len()) || a.pixels.is_empty() {
        return f64::NAN;
    }
    let errors = flip(a, b);
    let starts = |size: usize| (0..size.saturating_sub(WINDOW)).step_by(STEP).chain([size.saturating_sub(WINDOW)]);
    let average = |x: usize, y: usize| {
        let rows = errors.chunks_exact(a.width).skip(y).take(WINDOW);
        let (sum, count) = rows.fold((0.0, 0.0), |sum, row| row.iter().skip(x).take(WINDOW).fold(sum, |(sum, count), e| (sum + e, count + 1.0)));
        sum / count
    };
    conformance_register::largest(starts(a.height()).flat_map(|y| starts(a.width).map(move |x| (x, y))).map(|(x, y)| average(x, y)))
}

/// The error of each pixel, 0 to 1.
pub fn flip(a: &Picture, b: &Picture) -> Vec<f64> {
    let [a, b] = [a, b].map(|p| Plane { width: p.width, values: p.pixels.iter().map(|c| opponent(c.map(light))).collect() });
    let color = color_difference(&a, &b);
    let shape = shape_difference(&a, &b);
    color.into_iter().zip(shape).map(|(c, s)| pow(c, 1.0 - s)).collect()
}

// ---- Color: blurred as the eye does, then compared.

/// Contrast sensitivity: for each channel two bells, as share and width.
const SENSITIVITY: [[[f64; 2]; 2]; 3] = [[[1.0, 0.0047], [0.0, 1e-5]], [[1.0, 0.0053], [0.0, 1e-5]], [[34.1, 0.04], [13.5, 0.025]]];

fn color_difference(a: &Plane, b: &Plane) -> Vec<f64> {
    let widest = 0.04;
    // not a limit: how many pixels a bell reaches
    let radius = (3.0 * sqrt(widest / (2.0 * PI * PI)) * PIXELS_PER_DEGREE).ceil() as i32;
    let kernels = SENSITIVITY.map(|bells| bells.map(|[share, width]| bell(share, width, radius)));
    let total = kernels.each_ref().map(|pair| pair.iter().map(|(share, k)| share * k.iter().sum::<f64>().powi(2)).sum::<f64>());
    let seen = |plane: &Plane| {
        let blurred = [0, 1].map(|n| filter(plane, &[0, 1, 2].map(|c| kernels[c][n].1.clone()), &[0, 1, 2].map(|c| kernels[c][n].1.clone())));
        let sum = blurred[0].iter().zip(&blurred[1]).map(|(p, q)| std::array::from_fn(|c| (kernels[c][0].0 * p[c] + kernels[c][1].0 * q[c]) / total[c]));
        // not a limit: blurred colors can lie a little outside what a screen shows, and the measure cuts them there
        sum.map(|c: Color| perceived(from_opponent(c).map(|v| v.clamp(0.0, 1.0)))).collect::<Vec<_>>()
    };
    let most = pow(distance(perceived([0.0, 1.0, 0.0]), perceived([0.0, 0.0, 1.0])), 0.7);
    seen(a).into_iter().zip(seen(b)).map(|(a, b)| spread(pow(distance(a, b), 0.7), most)).collect()
}

/// A bell's height, and its shape along one line.
fn bell(share: f64, width: f64, radius: i32) -> (f64, Vec<f64>) {
    let at = |i: i32| exp(-PI * PI * (f64::from(i) / PIXELS_PER_DEGREE).powi(2) / width);
    (share * sqrt(PI / width), (-radius..=radius).map(at).collect())
}

/// The first 40% of the possible difference fill 95% of the scale.
fn spread(difference: f64, most: f64) -> f64 {
    let knee = 0.4 * most;
    // not a limit: the measure's own two straight lines
    if difference < knee { 0.95 / knee * difference } else { 0.95 + (difference - knee) / (most - knee) * 0.05 }
}

/// Lab, with colors weaker in the dark (Hunt).
fn perceived(light: Color) -> Color {
    let [l, a, b] = to_lab(to_xyz(light));
    [l, 0.01 * l * a, 0.01 * l * b]
}

/// City block in lightness, straight in color.
fn distance(a: Color, b: Color) -> f64 {
    (a[0] - b[0]).abs() + sqrt((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
}

// ---- Shape: edges and points that only one of the two has.

fn shape_difference(a: &Plane, b: &Plane) -> Vec<f64> {
    let deviation = 0.5 * 0.082 * PIXELS_PER_DEGREE;
    let radius = (3.0 * deviation).ceil() as i32; // not a limit: how many pixels a kernel reaches
    let line = |f: &dyn Fn(f64) -> f64| -> Vec<f64> { (-radius..=radius).map(f64::from).map(|x| f(x) * exp(-x * x / (2.0 * deviation * deviation))).collect() };
    let plain = balanced(line(&|_| 1.0));
    let edge = balanced(line(&|x| -x));
    let point = balanced(line(&|x| x * x / (deviation * deviation) - 1.0));
    let found = |plane: &Plane| {
        // Only lightness counts, so the three channels are free for three kernels at a time.
        let gray = Plane { width: plane.width, values: plane.values.iter().map(|c| [(c[0] + 16.0) / 116.0; 3]).collect() };
        let across = filter(&gray, &[edge.clone(), point.clone(), plain.clone()], &[plain.clone(), plain.clone(), edge.clone()]);
        let down = filter(&gray, &[plain.clone(), plain.clone(), plain.clone()], &[point.clone(), plain.clone(), plain.clone()]);
        let size = |a: f64, b: f64| sqrt(a * a + b * b);
        across.into_iter().zip(down).map(|(a, d)| [size(a[0], a[2]), size(a[1], d[0])]).collect::<Vec<_>>()
    };
    let compare = |a: [f64; 2], b: [f64; 2]| {
        let [edge, point] = [0, 1].map(|i| (a[i] - b[i]).abs());
        // not a limit: the measure takes the larger of the two
        sqrt(if edge < point { point } else { edge } / std::f64::consts::SQRT_2)
    };
    found(a).into_iter().zip(found(b)).map(|(a, b)| compare(a, b)).collect()
}

/// Scaled so that what is over zero adds up to 1, and what is under it to -1.
fn balanced(kernel: Vec<f64>) -> Vec<f64> {
    let below = |k: f64| k < 0.0; // not a limit: which side of zero a weight is on
    let sum = |side: bool| kernel.iter().filter(|k| below(**k) == side).sum::<f64>().abs();
    let [over, under] = [sum(false), sum(true)];
    kernel.iter().map(|k| k / if below(*k) { under } else { over }).collect()
}

/// Weighs the neighbors of every pixel along rows with one kernel and along columns with another, for each channel. Beyond
/// the picture its last pixel goes on.
fn filter(plane: &Plane, across: &[Vec<f64>; 3], down: &[Vec<f64>; 3]) -> Vec<Color> {
    let (width, height) = (plane.width, plane.values.len() / plane.width);
    // not a limit: the last pixel stands for those beyond the edge
    let reach = |at: usize, i: usize, radius: usize, size: usize| (at + i).saturating_sub(radius).min(size - 1);
    let mut rows = vec![[0.0; 3]; plane.values.len()];
    for (at, out) in rows.iter_mut().enumerate() {
        let (x, start) = (at % width, at - at % width);
        for c in 0..3 {
            out[c] = across[c].iter().enumerate().map(|(i, k)| k * plane.values[start + reach(x, i, across[c].len() / 2, width)][c]).sum();
        }
    }
    let sum = |at: usize, c: usize| -> f64 {
        down[c].iter().enumerate().map(|(i, k)| k * rows[reach(at / width, i, down[c].len() / 2, height) * width + at % width][c]).sum()
    };
    (0..rows.len()).map(|at| [0, 1, 2].map(|c| sum(at, c))).collect()
}

// ---- Color spaces.

const TO_XYZ: [Color; 3] = [
    [10_135_552.0 / 24_577_794.0, 8_788_810.0 / 24_577_794.0, 4_435_075.0 / 24_577_794.0],
    [2_613_072.0 / 12_288_897.0, 8_788_810.0 / 12_288_897.0, 887_015.0 / 12_288_897.0],
    [1_425_312.0 / 73_733_382.0, 8_788_810.0 / 73_733_382.0, 70_074_185.0 / 73_733_382.0],
];
const FROM_XYZ: [Color; 3] =
    [[3.241_003_233, -1.537_398_969, -0.498_615_882], [-0.969_224_252, 1.875_929_984, 0.041_554_226], [0.055_639_42, -0.204_011_206, 1.057_148_977]];

fn times(m: &[Color; 3], v: Color) -> Color {
    m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

fn to_xyz(light: Color) -> Color {
    times(&TO_XYZ, light)
}

/// Over the white of the screen.
fn over_white(xyz: Color) -> Color {
    let white = to_xyz([1.0; 3]);
    [0, 1, 2].map(|i| xyz[i] / white[i])
}

/// Lightness, red to green, yellow to blue, all in proportion to light.
fn opponent(light: Color) -> Color {
    let [x, y, z] = over_white(to_xyz(light));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn from_opponent([l, a, b]: Color) -> Color {
    let white = to_xyz([1.0; 3]);
    let y = (l + 16.0) / 116.0;
    times(&FROM_XYZ, [(y + a / 500.0) * white[0], y * white[1], (y - b / 200.0) * white[2]])
}

fn to_lab(xyz: Color) -> Color {
    let knee = 6.0 / 29.0;
    // not a limit: the two parts of the Lab curve
    let [x, y, z] = over_white(xyz).map(|t| if t > knee * knee * knee { pow(t, 1.0 / 3.0) } else { t / (3.0 * knee * knee) + 4.0 / 29.0 });
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}
