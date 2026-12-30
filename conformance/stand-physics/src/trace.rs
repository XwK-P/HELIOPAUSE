//! Reading what changes with time.

/// Seconds from the start of the question, going up, and the value then.
#[derive(Clone, Debug)]
pub struct Trace(pub Vec<(f64, f64)>);

impl Trace {
    /// The value at a time, in a straight line between the two samples around it. Not a number outside the trace.
    pub fn at(&self, time: f64) -> f64 {
        // not a limit: finds the sample to read
        let next = self.0.partition_point(|&(t, _)| t < time);
        let Some(&(after, value)) = self.0.get(next) else { return f64::NAN };
        if after == time {
            return value;
        }
        let Some(&(before, earlier)) = next.checked_sub(1).and_then(|n| self.0.get(n)) else { return f64::NAN };
        earlier + (value - earlier) * (time - before) / (after - before)
    }

    /// The first time from `from` on at which the value passes `level` on its way up.
    pub fn rises_to(&self, level: f64, from: f64) -> f64 {
        self.passes(level, from, 1.0)
    }

    /// The same on its way down.
    pub fn falls_to(&self, level: f64, from: f64) -> f64 {
        self.passes(level, from, -1.0)
    }

    fn passes(&self, level: f64, from: f64, sense: f64) -> f64 {
        let over = |value: f64| sense * (value - level);
        for two in self.0.windows(2) {
            let ((t0, v0), (t1, v1)) = (two[0], two[1]);
            // not a limit: finds where the curve crosses a level
            if t0 >= from && over(v0) < 0.0 && over(v1) >= 0.0 {
                return t0 + (t1 - t0) * (level - v0) / (v1 - v0);
            }
        }
        f64::NAN
    }

    /// The samples from one time to another, both included.
    pub fn between(&self, from: f64, to: f64) -> Trace {
        // not a limit: cuts out a stretch of time
        Trace(self.0.iter().copied().filter(|&(t, _)| t >= from && t <= to).collect())
    }

    /// How far a value is from everything that the trace holds between two times, 0 if it passes through it there. So a curve
    /// that is a little early or late isn't judged by its steepest stretch.
    pub fn misses(&self, value: f64, from: f64, to: f64) -> f64 {
        let ends = [(from, self.at(from)), (to, self.at(to))];
        let around: Vec<f64> = ends.iter().chain(&self.between(from, to).0).map(|&(_, seen)| seen - value).collect();
        let nearest = around.iter().map(|gap| gap.abs()).reduce(|a, b| if a.is_nan() || a < b { a } else { b }); // not a limit: finds the nearest sample
        // not a limit: tells whether the curve passes through the value
        let through = around.iter().any(|gap| *gap >= 0.0) && around.iter().any(|gap| *gap <= 0.0);
        let broken = around.iter().any(|gap| gap.is_nan());
        if broken {
            f64::NAN
        } else if through {
            0.0
        } else {
            nearest.unwrap_or(f64::NAN)
        }
    }

    pub fn values(&self) -> impl Iterator<Item = f64> + '_ {
        self.0.iter().map(|&(_, value)| value)
    }

    /// The area under the curve. Not a number if there are not two samples.
    pub fn sum(&self) -> f64 {
        let parts = self.0.windows(2).map(|two| (two[1].0 - two[0].0) * f64::midpoint(two[0].1, two[1].1));
        parts.reduce(|a, b| a + b).unwrap_or(f64::NAN)
    }

    /// When the value is highest, by its first sample.
    pub fn time_of_highest(&self) -> f64 {
        let mut best = (f64::NAN, f64::NAN);
        for &(t, value) in &self.0 {
            if value.is_nan() {
                return f64::NAN;
            }
            // not a limit: finds the highest sample
            if best.1.is_nan() || value > best.1 {
                best = (t, value);
            }
        }
        best.0
    }
}
