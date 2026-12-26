//! Frame times and what to say about them.

use std::collections::VecDeque;
use std::fmt;

/// Times of the last frames, for the display in the corner.
#[derive(Clone, Debug, Default)]
pub struct Recent {
    times: VecDeque<f32>,
    sum: f32,
}

/// How far back the display looks, s.
const SPAN: f32 = 4.0;

impl Recent {
    pub fn push(&mut self, seconds: f32) {
        self.times.push_back(seconds);
        self.sum += seconds;
        while self.sum > SPAN && self.times.len() > 2 {
            self.sum -= self.times.pop_front().unwrap_or(0.0);
        }
    }

    pub fn summary(&self) -> Option<Summary> {
        Summary::of(self.times.iter().copied())
    }
}

/// All in ms, except the rates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub frames: usize,
    pub average_ms: f64,
    pub median_ms: f64,
    /// The mean of the slowest hundredth of the frames, at least one.
    pub worst_percent_ms: f64,
    pub longest_ms: f64,
}

impl Summary {
    pub fn of(seconds: impl IntoIterator<Item = f32>) -> Option<Summary> {
        let mut ms: Vec<f64> = seconds.into_iter().map(|s| f64::from(s) * 1000.0).collect();
        if ms.is_empty() {
            return None;
        }
        ms.sort_by(f64::total_cmp);
        let mean = |s: &[f64]| s.iter().sum::<f64>() / s.len() as f64;
        let slowest = ms.len().div_ceil(100);
        Some(Summary {
            frames: ms.len(),
            average_ms: mean(&ms),
            median_ms: ms[ms.len() / 2],
            worst_percent_ms: mean(&ms[ms.len() - slowest..]),
            longest_ms: ms[ms.len() - 1],
        })
    }

    pub fn average_fps(&self) -> f64 {
        1000.0 / self.average_ms
    }

    /// Frames per second in the slowest hundredth of the frames ("1% low").
    pub fn low_fps(&self) -> f64 {
        1000.0 / self.worst_percent_ms
    }
}

/// For the corner of the picture.
impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.0} frames a second   slowest 1%: {:.0}", self.average_fps(), self.low_fps())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slowest_hundredth_is_averaged() {
        let times = (0..198).map(|_| 0.010).chain([0.050, 0.030]);
        let s = Summary::of(times).unwrap();
        assert_eq!(s.frames, 200);
        assert!((s.worst_percent_ms - 40.0).abs() < 1e-3);
        assert!((s.low_fps() - 25.0).abs() < 1e-3);
        assert!((s.longest_ms - 50.0).abs() < 1e-3);
        assert!((s.average_ms - (198.0 * 10.0 + 80.0) / 200.0).abs() < 1e-3);
    }

    #[test]
    fn recent_forgets() {
        let mut r = Recent::default();
        r.push(1.0);
        for _ in 0..500 {
            r.push(0.01);
        }
        assert!((r.summary().unwrap().longest_ms - 10.0).abs() < 1e-3);
    }
}
