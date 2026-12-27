//! TST-09: our own FLIP gives what its authors' program gives.

use conformance_register::{largest, report};
use conformance_views::flip::{flip, worst_window};
use conformance_views::picture::Picture;

/// What the authors' own program, flip-evaluator 1.7, gives for the two pictures below: the average of all pixels, the worst
/// window of 32 × 32 pixels, and the worst pixel.
const THEIRS: [f64; 3] = [0.238_187_9, 0.519_389_4, 0.974_691_3];

#[test]
fn the_measure_is_the_one_its_authors_wrote() {
    let [a, b] = made_up();
    let errors = flip(&a, &b);
    let ours = [errors.iter().sum::<f64>() / errors.len() as f64, worst_window(&a, &b), largest(errors)];
    report("TST-09", "error of the measure next to its authors' program", largest(ours.iter().zip(THEIRS).map(|(o, t)| (o - t).abs())));
}

/// Stripes, slopes and single dots in all colors, and the same with other colors, a shift and a hole.
fn made_up() -> [Picture; 2] {
    let picture = |color: fn(usize, usize) -> [usize; 3]| Picture {
        width: 112,
        pixels: (0..112 * 80).map(|i| color(i % 112, i / 112).map(|c| (c % 256) as u8)).collect(),
    };
    let first = |x: usize, y: usize| [x * 2 + y / 8 * 16, x * y / 16, (x ^ y) * 2];
    let second = |x: usize, y: usize| if x / 8 == 5 && y / 8 == 3 { [0; 3] } else { [x * 2 + y / 8 * 16 + 3, (x + 1) * y / 16, (x ^ y) * 2 + x / 4] };
    [picture(first), picture(second)]
}
