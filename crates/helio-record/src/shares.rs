//! What part each cause had in a limit that was passed (docs/simulation/15-prediction-and-explanation.md, PRE-M10, and
//! docs/design/record/04-the-why-trace.md, section 4.8).

use alloc::vec;
use alloc::vec::Vec;

/// Nearer to the limit than this, it is reached.
const REACHED: f64 = 1e-6;

/// The share of each input of a comparison between a load and its limit: what it adds to the logarithm of load over limit on its way
/// from its reference to what it was, averaged over all orders in which the inputs can go that way. Together they make 1. An input
/// that worked against the failure has less than 0.
///
/// `over` gives this logarithm, which must be finite, for some inputs as they were (`true`) and the others at their reference. It is
/// asked once for each of the 2ⁿ ways, so whoever has more than six inputs groups the rest.
///
/// All shares are 0 where the limit would have been reached with every input at its reference too, and where the inputs brought it no
/// nearer.
pub fn shares(inputs: usize, mut over: impl FnMut(&[bool]) -> f64) -> Vec<f64> {
    debug_assert!(inputs <= 6, "{inputs} inputs, and more than six have to be grouped");
    let mut as_it_was = vec![false; inputs];
    // By the number whose bits say which inputs were as they were, the first one lowest.
    let mut found = Vec::with_capacity(1 << inputs);
    for some in 0..1_usize << inputs {
        as_it_was.iter_mut().enumerate().for_each(|(input, was)| *was = some >> input & 1 == 1);
        found.push(over(&as_it_was));
    }
    let [reference, .., actual] = found[..] else { return Vec::new() };
    let change = actual - reference;
    if reference >= -REACHED || change <= 0.0 {
        return vec![0.0; inputs];
    }
    let part = |input: usize| {
        let without = (0..found.len()).filter(|some| some >> input & 1 == 0);
        without.map(|some| weight(inputs, some.count_ones()) * (found[some | 1 << input] - found[some])).sum::<f64>() / change
    };
    (0..inputs).map(part).collect()
}

/// In which share of all orders exactly these `before` inputs come before one of the `inputs`.
fn weight(inputs: usize, before: u32) -> f64 {
    let others = inputs as f64 - 1.0;
    let ways = (0..before).fold(1.0, |ways, n| ways * (others - f64::from(n)) / f64::from(n + 1));
    1.0 / (inputs as f64 * ways)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(are: &[f64], should: &[f64]) {
        let near = are.len() == should.len() && are.iter().zip(should).all(|(is, should)| (is - should).abs() < 1e-12);
        assert!(near, "{are:?} should be {should:?}");
    }

    /// Adds up what the inputs that were as they were bring.
    fn sum(start: f64, adds: &[f64], some: &[bool]) -> f64 {
        start + adds.iter().zip(some).filter(|(_, was)| **was).map(|(add, _)| add).sum::<f64>()
    }

    #[test]
    fn what_only_adds_up_has_its_own_part() {
        near(&shares(3, |some| sum(-1.0, &[1.5, 1.0, -0.5], some)), &[0.75, 0.5, -0.25]);
        near(&shares(1, |some| sum(-1.0, &[1.2], some)), &[1.0]);
    }

    #[test]
    fn what_works_only_together_is_shared_out_equally() {
        let both = |some: &[bool]| if some[0] && some[1] { 1.0 } else { -2.0 };
        near(&shares(2, both), &[0.5, 0.5]);
        near(&shares(3, both), &[0.5, 0.5, 0.0]);
        // The first alone brings 1 of 4, the second nothing, and both together all.
        near(&shares(2, |some| [-2.0, -1.0, -2.0, 2.0][usize::from(some[0]) + 2 * usize::from(some[1])]), &[0.625, 0.375]);
    }

    #[test]
    fn as_planned_nothing_has_a_share() {
        near(&shares(2, |some| sum(0.1, &[0.3, 0.2], some)), &[0.0, 0.0]);
        near(&shares(2, |some| sum(-1e-7, &[0.3, 0.2], some)), &[0.0, 0.0]);
        near(&shares(0, |_| 1.0), &[]);
    }

    #[test]
    fn six_inputs_add_up_to_one() {
        let of = shares(6, |some| {
            let load = some.iter().enumerate().fold(0.5, |load, (n, was)| if *was { load * (1.0 + 0.1 * n as f64) + 0.05 } else { load });
            load - 1.0
        });
        assert!((of.iter().sum::<f64>() - 1.0).abs() < 1e-12, "{of:?}");
    }
}
