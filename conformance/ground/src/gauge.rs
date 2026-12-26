//! Reads a round gauge as a person does: by where a line points among the ticks.

use std::f64::consts::{PI, TAU};

use crate::panel::Shown;
use crate::program::{numbers, text};

/// The scale of one gauge, found from its ticks.
pub struct Dial {
    pivot: [f64; 2],
    /// Direction and value of each tick with a label, from the lowest value to the highest. Directions only grow or only fall.
    ticks: Vec<(f64, f64)>,
}

impl Dial {
    pub fn of(shown: &Shown, address: &str) -> Dial {
        let labeled: Vec<([f64; 4], f64)> = shown
            .marks
            .iter()
            .filter(|m| m["of"] == address && m["kind"] == "tick" && !m["label"].is_null())
            .map(|m| (numbers(&m["line"]), value(text(m, "label"))))
            .collect();
        let lines: Vec<[f64; 4]> = shown.lines(address, "tick");
        let pivot = pivot(&lines);
        let mut ticks: Vec<(f64, f64)> = labeled.iter().map(|(line, value)| (direction(pivot, *line), *value)).collect();
        ticks.sort_by(|a, b| a.1.total_cmp(&b.1));
        // A dial's scale is less than a full turn and its ticks are close together, so from tick to tick take the short way.
        for i in 1..ticks.len() {
            ticks[i].0 = ticks[i - 1].0 + short_way(ticks[i].0 - ticks[i - 1].0);
        }
        Dial { pivot, ticks }
    }

    /// The values at the two ends of the scale.
    pub fn ends(&self) -> [f64; 2] {
        let [first, .., last] = self.ticks[..] else { panic!("a gauge has a tick with a label at both ends of its scale") };
        [first.1, last.1]
    }

    /// The value that a line points at, by the two ticks with a label that it stands between, or the last two before the end that it is past.
    pub fn read(&self, line: [f64; 4]) -> f64 {
        let at = direction(self.pivot, line);
        let from_middle = |pair: &[(f64, f64)]| short_way(at - (pair[0].0 + pair[1].0) / 2.0);
        let outside = |pair: &[(f64, f64)]| from_middle(pair).abs() - (pair[1].0 - pair[0].0).abs() / 2.0;
        let mut pairs: Vec<&[(f64, f64)]> = self.ticks.windows(2).collect();
        pairs.sort_by(|a, b| outside(a).total_cmp(&outside(b)));
        let Some([(from, low), (to, high)]) = pairs.first().map(|pair| [pair[0], pair[1]]) else { return f64::NAN };
        (low + high) / 2.0 + short_way(at - (from + to) / 2.0) / (to - from) * (high - low)
    }

    /// How far a line's own direction is from the ray on which its outer end lies, in radians. The two agree when it lies on that ray.
    pub fn slant(&self, line: [f64; 4]) -> f64 {
        let [x1, y1, x2, y2] = line;
        short_way((y2 - y1).atan2(x2 - x1) - direction(self.pivot, line)).abs()
    }
}

/// A label may have a proper minus sign.
fn value(label: &str) -> f64 {
    label.replace('−', "-").parse().unwrap_or_else(|_| panic!("the label {label:?} is not a number"))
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
