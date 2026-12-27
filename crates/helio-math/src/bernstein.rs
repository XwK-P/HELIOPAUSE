//! Polynomials on one stretch, from 0 at its start to 1 at its end, by their Bernstein coefficients.
//!
//! The value never leaves the range of the coefficients, and between the two ends it changes sign at most as often as
//! they do. So up to rounding they prove, without sampling, that there is no zero between the ends, or exactly one
//! (docs/tech/02, section 6). A zero at an end itself is for the caller to look at.

use crate::chebyshev::TERMS;
use crate::{max, min};

/// The highest degree: the product of two series of `chebyshev::TERMS` terms.
pub const MOST: usize = 2 * (TERMS - 1);

/// Binomial coefficients up to `MOST`. All of them are exact.
const CHOOSE: [[f64; MOST + 1]; MOST + 1] = {
    let mut c = [[0.0; MOST + 1]; MOST + 1];
    let mut n = 0;
    while n <= MOST {
        c[n][0] = 1.0;
        let mut k = 1;
        while k <= n {
            c[n][k] = c[n - 1][k - 1] + c[n - 1][k];
            k += 1;
        }
        n += 1;
    }
    c
};

/// The coefficients of each Chebyshev polynomial at the degree of a whole series.
const CHEBYSHEV: [[f64; TERMS]; TERMS] = {
    let mut all = [[0.0; TERMS]; TERMS];
    let mut k = 0;
    while k < TERMS {
        // At its own degree k they are ± C(2k, 2i) / C(k, i). Then the degree is raised to the common one.
        let mut i = 0;
        while i <= k {
            let sign = if (k - i).is_multiple_of(2) { 1.0 } else { -1.0 };
            let own = sign * CHOOSE[2 * k][2 * i] / CHOOSE[k][i];
            let mut j = 0;
            while j < TERMS - k {
                all[k][i + j] += own * CHOOSE[k][i] * CHOOSE[TERMS - 1 - k][j] / CHOOSE[TERMS - 1][i + j];
                j += 1;
            }
            i += 1;
        }
        k += 1;
    }
    all
};

#[derive(Clone, Copy, Debug)]
pub struct Bernstein {
    degree: usize,
    c: [f64; MOST + 1],
}

impl Bernstein {
    pub fn constant(x: f64) -> Bernstein {
        let mut c = [0.0; MOST + 1];
        c[0] = x;
        Bernstein { degree: 0, c }
    }

    /// The same polynomial as a Chebyshev series on the same stretch.
    pub fn from_chebyshev(series: &[f64; TERMS]) -> Bernstein {
        let mut c = [0.0; MOST + 1];
        // From the smallest terms to the largest, so that these are rounded once.
        for (ck, row) in series.iter().zip(&CHEBYSHEV).rev() {
            for (sum, t) in c.iter_mut().zip(row) {
                *sum += ck * t;
            }
        }
        Bernstein { degree: TERMS - 1, c }
    }

    /// The polynomial through these values, which lie at even distances from the start to the end. There may be 1 to 14.
    pub fn through(values: &[f64]) -> Bernstein {
        let place = |i: usize| i as f64 / (values.len() - 1) as f64;
        let mut differences = [0.0; TERMS];
        let differences = &mut differences[..values.len()];
        differences.copy_from_slice(values);
        for order in 1..values.len() {
            for i in (order..values.len()).rev() {
                differences[i] = (differences[i] - differences[i - 1]) / (place(i) - place(i - order));
            }
        }
        // Newton's form, from the inside out: times (x − place) = x (1 − place) − (1 − x) place, plus the next one.
        let mut sum = Bernstein::constant(differences[values.len() - 1]);
        for (i, difference) in differences[..values.len() - 1].iter().enumerate().rev() {
            sum = sum.times_from_start().scaled(1.0 - place(i)).plus(&sum.times_to_end().scaled(-place(i))).plus_constant(*difference);
        }
        sum
    }

    fn coefficients(&self) -> &[f64] {
        &self.c[..=self.degree]
    }

    fn map(mut self, f: impl Fn(f64) -> f64) -> Bernstein {
        for c in &mut self.c[..=self.degree] {
            *c = f(*c);
        }
        self
    }

    pub fn plus_constant(self, x: f64) -> Bernstein {
        self.map(|c| c + x)
    }

    pub fn scaled(self, s: f64) -> Bernstein {
        self.map(|c| c * s)
    }

    /// Times the way from the start, x.
    pub fn times_from_start(&self) -> Bernstein {
        self.weighted(|i, n| if i == 0 { 0.0 } else { self.c[i - 1] * i as f64 / n as f64 })
    }

    /// Times the way to the end, 1 − x.
    pub fn times_to_end(&self) -> Bernstein {
        self.weighted(|i, n| if i == n { 0.0 } else { self.c[i] * (n - i) as f64 / n as f64 })
    }

    /// The same polynomial written with one more degree.
    fn raised(&self) -> Bernstein {
        self.weighted(|i, n| {
            let before = if i == 0 { 0.0 } else { self.c[i - 1] * i as f64 };
            let after = if i == n { 0.0 } else { self.c[i] * (n - i) as f64 };
            (before + after) / n as f64
        })
    }

    fn weighted(&self, coefficient: impl Fn(usize, usize) -> f64) -> Bernstein {
        let degree = self.degree + 1;
        let mut c = [0.0; MOST + 1];
        for (i, to) in c[..=degree].iter_mut().enumerate() {
            *to = coefficient(i, degree);
        }
        Bernstein { degree, c }
    }

    pub fn plus(&self, o: &Bernstein) -> Bernstein {
        let (mut low, mut sum) = if self.degree < o.degree { (*self, *o) } else { (*o, *self) };
        while low.degree < sum.degree {
            low = low.raised();
        }
        for (a, b) in sum.c.iter_mut().zip(&low.c) {
            *a += b;
        }
        sum
    }

    pub fn minus(&self, o: &Bernstein) -> Bernstein {
        self.plus(&o.scaled(-1.0))
    }

    /// The product. The degrees may add up to `MOST`.
    pub fn times(&self, o: &Bernstein) -> Bernstein {
        let degree = self.degree + o.degree;
        let mut c = [0.0; MOST + 1];
        for (i, a) in self.coefficients().iter().enumerate() {
            for (j, b) in o.coefficients().iter().enumerate() {
                c[i + j] += CHOOSE[self.degree][i] * a * (CHOOSE[o.degree][j] * b);
            }
        }
        for (i, sum) in c[..=degree].iter_mut().enumerate() {
            *sum /= CHOOSE[degree][i];
        }
        Bernstein { degree, c }
    }

    /// The derivative along the stretch, by x.
    pub fn slope(&self) -> Bernstein {
        if self.degree == 0 {
            return Bernstein::constant(0.0);
        }
        let mut c = [0.0; MOST + 1];
        for (to, pair) in c.iter_mut().zip(self.coefficients().windows(2)) {
            *to = (pair[1] - pair[0]) * self.degree as f64;
        }
        Bernstein { degree: self.degree - 1, c }
    }

    /// The two parts before and after x, each as a stretch of its own (de Casteljau).
    pub fn split(&self, x: f64) -> (Bernstein, Bernstein) {
        let (mut before, mut after) = (*self, *self);
        for (step, c) in before.c[..=self.degree].iter_mut().enumerate().skip(1) {
            blend(&mut after.c[..self.degree + 2 - step], x);
            *c = after.c[0];
        }
        (before, after)
    }

    /// The part from one place to another, as a stretch of its own.
    pub fn part(&self, from: f64, to: f64) -> Bernstein {
        let start = if to < 1.0 { self.split(to).0 } else { *self };
        if from > 0.0 { start.split(from / to).1 } else { start }
    }

    pub fn at(&self, x: f64) -> f64 {
        let mut c = self.c;
        for count in (2..=self.degree + 1).rev() {
            blend(&mut c[..count], x);
        }
        c[0]
    }

    /// Bounds of the value on the whole stretch.
    pub fn bounds(&self) -> (f64, f64) {
        self.coefficients().iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &c| (min(low, c), max(high, c)))
    }

    /// Whether the value is above zero just after the start, `None` if it is zero everywhere.
    pub fn starts_above(&self) -> Option<bool> {
        self.coefficients().iter().find(|c| **c != 0.0).map(|c| *c > 0.0)
    }

    /// Whether the value is above zero just before the end, `None` if it is zero everywhere.
    pub fn ends_above(&self) -> Option<bool> {
        self.coefficients().iter().rfind(|c| **c != 0.0).map(|c| *c > 0.0)
    }

    /// Whether the value rises at the start.
    pub fn starts_rising(&self) -> bool {
        self.slope().starts_above() == Some(true)
    }

    /// How often the coefficients change sign. There are as many zeros inside, or fewer by an even number.
    pub fn sign_changes(&self) -> usize {
        let signs = self.coefficients().iter().filter(|c| **c != 0.0).map(|c| *c > 0.0);
        let mut last = None;
        signs.filter(|sign| last.replace(*sign).is_some_and(|l| l != *sign)).count()
    }
}

/// Moves each coefficient toward the next one. The last stays.
fn blend(c: &mut [f64], x: f64) {
    for i in 1..c.len() {
        c[i - 1] = c[i - 1] * (1.0 - x) + c[i] * x;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chebyshev;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-13 * (1.0 + b.abs())
    }

    /// (x − a)(x − b)…
    fn with_zeros(zeros: &[f64]) -> Bernstein {
        let one = Bernstein::constant(1.0);
        zeros.iter().fold(one, |p, z| p.times(&one.times_from_start().plus_constant(-z)))
    }

    #[test]
    fn says_the_same_as_a_chebyshev_series() {
        let mut series = [0.0; TERMS];
        for (k, c) in series.iter_mut().enumerate() {
            *c = [1.0, -0.7, 0.4][k % 3] / (k + 1) as f64;
        }
        let same = Bernstein::from_chebyshev(&series);
        for x in [0.0, 0.1, 0.35, 0.5, 0.9, 1.0] {
            let [value, slope, _] = chebyshev::derivatives(&series, 2.0 * x - 1.0);
            assert!((same.at(x) - value).abs() < 1e-11);
            assert!((same.slope().at(x) - 2.0 * slope).abs() < 1e-9);
        }
    }

    #[test]
    fn adds_multiplies_and_cuts() {
        let (p, q) = (with_zeros(&[0.2, 0.6, 1.5]), with_zeros(&[-1.0]).scaled(3.0));
        let (sum, difference, product) = (p.plus(&q), q.minus(&p), p.times(&q));
        for x in [0.0, 0.25, 0.7, 1.0] {
            let (a, b) = ((x - 0.2) * (x - 0.6) * (x - 1.5), 3.0 * (x + 1.0));
            assert!(close(sum.at(x), a + b) && close(difference.at(x), b - a) && close(product.at(x), a * b));
            assert!(close(p.times_from_start().at(x), a * x) && close(p.times_to_end().at(x), a * (1.0 - x)));
            assert!(close(p.part(0.3, 0.8).at(x), p.at(0.3 + 0.5 * x)));
        }
    }

    #[test]
    fn goes_through_given_values() {
        let p = with_zeros(&[0.2, 0.6, 1.5, 3.0]).plus_constant(7.0);
        let values: [f64; 6] = core::array::from_fn(|i| p.at(i as f64 / 5.0));
        let same = Bernstein::through(&values);
        assert!([0.0, 0.1, 0.33, 0.85, 1.0].into_iter().all(|x| close(same.at(x), p.at(x))));
    }

    #[test]
    fn its_coefficients_bound_it_and_count_its_zeros() {
        let p = with_zeros(&[0.2, 0.6, 1.5]);
        assert_eq!((p.starts_above(), p.ends_above(), p.starts_rising()), (Some(false), Some(false), true));
        assert_eq!([p.part(0.0, 0.3), p.part(0.3, 0.7)].map(|p| (p.starts_above(), p.ends_above())), [(Some(false), Some(true)), (Some(true), Some(false))]);
        assert_eq!((p.part(0.0, 0.1).sign_changes(), p.part(0.1, 0.3).sign_changes(), p.part(0.1, 0.9).sign_changes()), (0, 1, 2));
        let (low, high) = p.bounds();
        assert!((0..=100).all(|n| (low..=high).contains(&p.at(f64::from(n) / 100.0))));
    }
}
