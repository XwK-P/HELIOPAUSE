//! Chebyshev series on one stretch, from −1 at its start to 1 at its end.

/// How many coefficients a series has (ORB-M1).
pub const TERMS: usize = 14;

/// The value of a series, by the recurrence of Clenshaw.
#[inline]
pub fn value(c: &[f64; TERMS], tau: f64) -> f64 {
    let twice = 2.0 * tau;
    let (mut b1, mut b2) = (0.0, 0.0);
    for &ck in c[1..].iter().rev() {
        (b1, b2) = (ck + twice * b1 - b2, b1);
    }
    c[0] + tau * b1 - b2
}

/// The value of a series and its first and second derivatives by τ.
#[inline]
pub fn derivatives(c: &[f64; TERMS], tau: f64) -> [f64; 3] {
    let twice = 2.0 * tau;
    let (mut b1, mut b2) = (0.0, 0.0);
    let (mut d1, mut d2) = (0.0, 0.0);
    let (mut e1, mut e2) = (0.0, 0.0);
    for &ck in c[1..].iter().rev() {
        (e1, e2) = (4.0 * d1 + twice * e1 - e2, e1);
        (d1, d2) = (2.0 * b1 + twice * d1 - d2, d1);
        (b1, b2) = (ck + twice * b1 - b2, b1);
    }
    [c[0] + tau * b1 - b2, b1 + tau * d1 - d2, 2.0 * d1 + tau * e1 - e2]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1 + 2τ − 3(2τ² − 1) + 4(4τ³ − 3τ) = 4 − 10τ − 6τ² + 16τ³.
    const SERIES: [f64; TERMS] = [1.0, 2.0, -3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

    #[test]
    fn matches_the_written_out_polynomial() {
        for t in [-1.0, -0.375, 0.0, 0.5, 1.0] {
            let expected = [4.0 - 10.0 * t - 6.0 * t * t + 16.0 * t * t * t, -10.0 - 12.0 * t + 48.0 * t * t, -12.0 + 96.0 * t];
            assert_eq!(derivatives(&SERIES, t), expected);
            assert_eq!(value(&SERIES, t), expected[0]);
        }
    }

    #[test]
    fn the_last_term_is_a_cosine() {
        let mut c = [0.0; TERMS];
        c[TERMS - 1] = 1.0;
        for angle in [0.1, 1.0, 2.0, 3.0] {
            assert!((value(&c, crate::cos(angle)) - crate::cos(13.0 * angle)).abs() < 1e-13);
        }
    }
}
