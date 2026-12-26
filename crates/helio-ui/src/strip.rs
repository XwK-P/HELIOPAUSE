//! Chamber pressure against time: the Line as the game always draws it. Predicted is thin and
//! dashed, its band is hatched, live is solid and heavier, all in one color, so they stay apart
//! in gray (game design 8.7).
//!
//! It is drawn here, pixel by pixel, so the desktop game and the browser show the same strip.

/// What rehearsals say the pressure will do, as fractions of full scale.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prediction {
    /// Test clock of the first value and time between values, s.
    pub start: f32,
    pub step: f32,
    pub line: Vec<f32>,
    pub low: Vec<f32>,
    pub high: Vec<f32>,
}

impl Prediction {
    /// The mean of the runs is the best guess. Their spread makes the band.
    pub fn from_runs(start: f32, step: f32, runs: &[Vec<f32>]) -> Prediction {
        let length = runs.iter().map(Vec::len).min().unwrap_or(0);
        let line: Vec<f32> = (0..length).map(|i| runs.iter().map(|r| r[i]).sum::<f32>() / runs.len() as f32).collect();
        // Instruments scatter too, so the band never closes to nothing.
        const SCATTER: f32 = 0.012;
        let edge = |pick: fn(f32, f32) -> f32, i: usize| runs.iter().filter_map(|r| r.get(i).copied()).reduce(pick).unwrap_or(0.0);
        let low = (0..line.len()).map(|i| (edge(f32::min, i) - SCATTER).max(0.0)).collect();
        let high = (0..line.len()).map(|i| edge(f32::max, i) + SCATTER).collect();
        Prediction { start, step, line, low, high }
    }

    fn end(&self) -> f32 {
        self.start + self.step * self.line.len().saturating_sub(1) as f32
    }

    fn at(values: &[f32], x: f32) -> f32 {
        let i = x.max(0.0) as usize;
        let a = values.get(i).copied().unwrap_or(0.0);
        let b = values.get(i + 1).copied().unwrap_or(a);
        a + (b - a) * (x - i as f32).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Strip {
    prediction: Prediction,
    /// Test clock and fraction of full scale.
    live: Vec<(f32, f32)>,
}

const INK: [u8; 3] = [226, 232, 240];
/// Room above the band and below zero, as fractions of the height.
const TOP: f32 = 0.06;
const BOTTOM: f32 = 0.12;

impl Strip {
    /// A clean strip for the next test.
    pub fn expect(&mut self, prediction: Prediction) {
        self.prediction = prediction;
        self.live.clear();
    }

    pub fn clear_live(&mut self) {
        self.live.clear();
    }

    pub fn record(&mut self, clock: f32, fraction: f32) {
        let step = self.prediction.step.max(0.02) * 0.5;
        if self.live.last().is_none_or(|(t, _)| clock - t >= step) && clock >= self.prediction.start {
            self.live.push((clock, fraction.clamp(0.0, 1.0)));
        }
    }

    /// Whole tens of seconds on the strip, and how far along it each lies, 0 to 1.
    pub fn marks(&self) -> Vec<(i32, f32)> {
        let (start, end) = (self.prediction.start, self.prediction.end());
        (0..).map(|i| i * 10).take_while(|t| (*t as f32) < end).map(|t| (t, (t as f32 - start) / (end - start))).collect()
    }

    /// Paints `size` pixels of straight-alpha RGBA. `scale` is how many pixels make one point.
    pub fn draw(&self, pixels: &mut [u8], size: [usize; 2], scale: f32) {
        let mut canvas = Canvas { pixels, size };
        canvas.clear();
        if self.prediction.line.len() < 2 {
            return;
        }
        let [w, h] = size.map(|v| v as f32);
        let y_of = |fraction: f32| h * (1.0 - BOTTOM) - fraction * h * (1.0 - BOTTOM - TOP);
        let (start, end) = (self.prediction.start, self.prediction.end());
        let x_of = |clock: f32| (clock - start) / (end - start) * (w - 1.0);

        let zero = y_of(0.0);
        for (t, along) in self.marks() {
            let tall = if t == 0 { h } else { zero + 0.05 * h };
            canvas.column(along * (w - 1.0), if t == 0 { 0.0 } else { zero }, tall, scale, 0.30);
        }
        for x in 0..size[0] {
            let i = x as f32 / (w - 1.0) * (self.prediction.line.len() - 1) as f32;
            canvas.blend(x, zero as usize, 0.30);
            let (low, high) = (y_of(Prediction::at(&self.prediction.low, i)), y_of(Prediction::at(&self.prediction.high, i)));
            for y in high.max(0.0) as usize..=(low as usize).min(size[1] - 1) {
                let hatch = (x + y) as f32 / scale % 5.0 < 1.0;
                canvas.blend(x, y, if hatch { 0.42 } else { 0.05 });
            }
        }
        self.dashes(&mut canvas, &y_of, scale);
        for pair in self.live.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(t, f)| [x_of(t), y_of(f)]);
            canvas.line(a, b, 2.6 * scale, 1.0);
        }
        if let Some((t, f)) = self.live.last() {
            canvas.line([x_of(*t), y_of(*f)], [x_of(*t), y_of(*f)], 6.0 * scale, 1.0);
        }
    }

    fn dashes(&self, canvas: &mut Canvas, y_of: &dyn Fn(f32) -> f32, scale: f32) {
        let w = canvas.size[0] as f32 - 1.0;
        let point = |x: f32| [x, y_of(Prediction::at(&self.prediction.line, x / w * (self.prediction.line.len() - 1) as f32))];
        let (mut x, mut run) = (0.0, 0.0);
        let mut last = point(0.0);
        while x < w {
            x += 1.0;
            let next = point(x);
            run += (next[0] - last[0]).hypot(next[1] - last[1]) / scale;
            if run % 9.0 < 5.5 {
                canvas.line(last, next, 1.2 * scale, 0.85);
            }
            last = next;
        }
    }
}

struct Canvas<'a> {
    pixels: &'a mut [u8],
    size: [usize; 2],
}

impl Canvas<'_> {
    fn clear(&mut self) {
        for p in self.pixels.as_chunks_mut::<4>().0 {
            *p = [INK[0], INK[1], INK[2], 0];
        }
    }

    /// Everything has one color, so only the alpha changes. The strongest mark wins.
    fn blend(&mut self, x: usize, y: usize, alpha: f32) {
        if x < self.size[0] && y < self.size[1] {
            let a = &mut self.pixels[(y * self.size[0] + x) * 4 + 3];
            *a = (*a).max((alpha.clamp(0.0, 1.0) * 255.0) as u8);
        }
    }

    fn column(&mut self, x: f32, top: f32, bottom: f32, width: f32, alpha: f32) {
        self.line([x, top], [x, bottom], width, alpha);
    }

    /// A line with round ends and soft edges.
    fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, alpha: f32) {
        let r = width / 2.0;
        let size = self.size;
        let range = |i: usize| {
            let (lo, hi) = (a[i].min(b[i]) - r - 1.0, a[i].max(b[i]) + r + 1.0);
            lo.max(0.0) as usize..(hi.max(0.0) as usize + 1).min(size[i])
        };
        let d = [b[0] - a[0], b[1] - a[1]];
        let length2 = d[0] * d[0] + d[1] * d[1];
        for y in range(1) {
            for x in range(0) {
                let p = [x as f32 - a[0], y as f32 - a[1]];
                let t = if length2 > 0.0 { ((p[0] * d[0] + p[1] * d[1]) / length2).clamp(0.0, 1.0) } else { 0.0 };
                let distance = (p[0] - t * d[0]).hypot(p[1] - t * d[1]);
                self.blend(x, y, alpha * (r + 0.5 - distance).clamp(0.0, 1.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip() -> Strip {
        let run = |level: f32| (0..100).map(|i| if i < 20 { 0.0 } else { level }).collect::<Vec<_>>();
        let mut s = Strip::default();
        s.expect(Prediction::from_runs(-2.0, 0.1, &[run(0.6), run(0.55), run(0.65)]));
        s
    }

    #[test]
    fn the_band_holds_every_run() {
        let p = strip().prediction;
        assert!(p.low[50] < 0.55 && p.high[50] > 0.65 && p.line[50] == 0.6);
        assert_eq!(p.low[0], 0.0);
    }

    #[test]
    fn live_and_predicted_differ_without_color() {
        let mut s = strip();
        for i in 0..40 {
            s.record(i as f32 * 0.1, 0.9);
        }
        let size = [300, 80];
        let mut pixels = vec![0; size[0] * size[1] * 4];
        s.draw(&mut pixels, size, 1.0);
        let strong = pixels.as_chunks::<4>().0.iter().filter(|p| p[3] == 255).count();
        assert!(strong > 80, "the live trace is solid: {strong}");
        assert!(pixels.as_chunks::<4>().0.iter().all(|p| p[..3] == INK));
    }

    #[test]
    fn marks_are_whole_tens() {
        let mut s = Strip::default();
        s.expect(Prediction::from_runs(-3.0, 0.5, &[vec![0.0; 67]]));
        let marks = s.marks();
        assert_eq!(marks.iter().map(|(t, _)| *t).collect::<Vec<_>>(), [0, 10, 20]);
        assert!((marks[0].1 - 0.1).abs() < 0.02);
    }
}
