//! Reads a round gauge as a person does: by where a line points among the ticks.

use std::f64::consts::{PI, TAU};

use serde_json::Value;

use crate::panel::Shown;
use crate::program::{numbers, text};

/// The scale of one gauge, found from its ticks.
pub struct Dial {
    pub pivot: [f64; 2],
    /// From the pivot to the outer end of the longest tick.
    pub radius: f64,
    /// Direction and value of each tick with a label, from the lowest value to the highest. Directions only grow or only fall.
    ticks: Vec<(f64, f64)>,
    /// The lines and the values of the ticks with a label.
    labeled: Vec<([f64; 4], f64)>,
    /// The ticks without a label.
    between: Vec<[f64; 4]>,
}

impl Dial {
    pub fn of(shown: &Shown, address: &str) -> Dial {
        let all = shown.lines(address, "tick");
        let pivot = pivot(&all);
        let mut long: Vec<f64> = all.iter().map(|line| (line[2] - pivot[0]).hypot(line[3] - pivot[1])).collect();
        long.sort_by(f64::total_cmp);
        let radius = *long.last().expect("a gauge has ticks");
        let (labeled, between): (Vec<&Value>, Vec<&Value>) =
            shown.marks.iter().filter(|m| m["of"] == address && m["kind"] == "tick").partition(|m| !m["label"].is_null());
        let labeled: Vec<([f64; 4], f64)> = labeled.into_iter().map(|m| (numbers(&m["line"]), labeled_value(text(m, "label")))).collect();
        let mut ticks: Vec<(f64, f64)> = labeled.iter().map(|(line, value)| (direction(pivot, *line), *value)).collect();
        ticks.sort_by(|a, b| a.1.total_cmp(&b.1));
        // A dial's scale is less than a full turn and its ticks are close together, so from tick to tick take the short way.
        for i in 1..ticks.len() {
            ticks[i].0 = ticks[i - 1].0 + short_way(ticks[i].0 - ticks[i - 1].0);
        }
        Dial { pivot, radius, ticks, labeled, between: between.into_iter().map(|m| numbers(&m["line"])).collect() }
    }

    /// The values at the two ends of the scale.
    pub fn ends(&self) -> [f64; 2] {
        let [first, .., last] = self.ticks[..] else { panic!("a gauge has a tick with a label at both ends of its scale") };
        [first.1, last.1]
    }

    /// The tick with a label that is nearest to this value.
    pub fn tick_at(&self, value: f64) -> [f64; 4] {
        let mut near: Vec<(f64, [f64; 4])> = self.labeled.iter().map(|&(line, label)| ((label - value).abs(), line)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.first().expect("a gauge has a tick with a label").1
    }

    /// Whether the values grow clockwise, as on every instrument.
    pub fn is_clockwise(&self) -> bool {
        // On a screen y grows downward, and so does the angle clockwise.
        self.ticks.windows(2).all(|pair| pair[1].0 > pair[0].0) // not a limit: which way round the scale goes
    }

    /// Whether this line reaches at least half as far from the pivot as the ticks.
    pub fn is_long(&self, line: [f64; 4]) -> bool {
        self.far_end(line).1 >= self.radius / 2.0 // not a limit: whether a person sees where it points
    }

    /// The end of a line that is farther from the pivot, as its direction and its distance. A person takes that one for the point.
    fn far_end(&self, [x1, y1, x2, y2]: [f64; 4]) -> (f64, f64) {
        let mut ends = [[x1, y1], [x2, y2]].map(|[x, y]| {
            let (across, down) = (x - self.pivot[0], y - self.pivot[1]);
            (down.atan2(across), across.hypot(down))
        });
        ends.sort_by(|a, b| a.1.total_cmp(&b.1));
        ends[1]
    }

    /// The value that a line points at, by the two ticks with a label that it stands between, or the last two before the end that it is past.
    pub fn read(&self, line: [f64; 4]) -> f64 {
        let at = self.far_end(line).0;
        let from_middle = |pair: &[(f64, f64)]| short_way(at - (pair[0].0 + pair[1].0) / 2.0);
        let outside = |pair: &[(f64, f64)]| from_middle(pair).abs() - (pair[1].0 - pair[0].0).abs() / 2.0;
        let mut pairs: Vec<&[(f64, f64)]> = self.ticks.windows(2).collect();
        pairs.sort_by(|a, b| outside(a).total_cmp(&outside(b)));
        let Some([(from, low), (to, high)]) = pairs.first().map(|pair| [pair[0], pair[1]]) else { return f64::NAN };
        (low + high) / 2.0 + short_way(at - (from + to) / 2.0) / (to - from) * (high - low)
    }

    /// How far a line is from lying on a ray, as the angle at which its outer end sees the inner one beside the ray, in radians.
    pub fn slant(&self, line: [f64; 4]) -> f64 {
        let ([x, y], [x1, y1, x2, y2]) = (self.pivot, line);
        let long = (x2 - x).hypot(y2 - y);
        (((x2 - x) * (y1 - y) - (y2 - y) * (x1 - x)) / (long * long)).abs()
    }

    /// How far each tick without a label is from its place, if the ticks between two labels divide the scale there into equal
    /// parts. In the unit of the labels.
    pub fn uneven(&self) -> Vec<f64> {
        let mut values: Vec<f64> = self.between.iter().map(|&line| self.read(line)).collect();
        values.sort_by(f64::total_cmp);
        let mut errors = Vec::new();
        for pair in self.ticks.windows(2) {
            let (low, high) = (pair[0].1, pair[1].1);
            let inside: Vec<f64> = values.iter().copied().filter(|&v| low < v && v < high).collect(); // not a limit: between which labels a tick stands
            let part = (high - low) / (inside.len() + 1) as f64;
            errors.extend(inside.iter().enumerate().map(|(n, v)| (v - low - (n + 1) as f64 * part).abs()));
        }
        // One that stands between no two labels has no place at all.
        if errors.len() != values.len() {
            errors.push(f64::NAN);
        }
        errors
    }
}

/// The value of a printed number, which may have a proper minus sign.
pub fn value(printed: &str) -> Option<f64> {
    printed.replace('−', "-").parse().ok()
}

fn labeled_value(label: &str) -> f64 {
    value(label).unwrap_or_else(|| panic!("the label {label:?} is not a number"))
}

/// From the pivot to the outer end of a line.
fn direction(pivot: [f64; 2], line: [f64; 4]) -> f64 {
    (line[3] - pivot[1]).atan2(line[2] - pivot[0])
}

/// The same turn, from half a turn back to half a turn on.
fn short_way(turn: f64) -> f64 {
    (turn + PI).rem_euclid(TAU) - PI
}

/// The point nearest to all of these lines, made longer on both sides.
fn pivot(lines: &[[f64; 4]]) -> [f64; 2] {
    let (mut a, mut b, mut c, mut p, mut q) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for [x1, y1, x2, y2] in lines {
        let long = (x2 - x1).hypot(y2 - y1);
        let (nx, ny) = ((y1 - y2) / long, (x2 - x1) / long);
        let away = nx * x1 + ny * y1;
        a += nx * nx;
        b += nx * ny;
        c += ny * ny;
        p += nx * away;
        q += ny * away;
    }
    let whole = a * c - b * b;
    [(p * c - q * b) / whole, (q * a - p * b) / whole]
}
