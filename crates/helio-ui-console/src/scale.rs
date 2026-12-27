//! Which numbers a gauge's scale gets, and how a number is printed.

/// The steps from one number to the next, before the power of ten, and into how many parts the ticks may divide each.
const STEPS: [(f64, &[usize]); 4] = [(1.0, &[5, 2, 1]), (2.0, &[4, 2, 1]), (2.5, &[5, 1]), (5.0, &[5, 1])];
/// More numbers than this are no easier to read.
const MOST: usize = 9;
/// A number stands no closer to one at an end of the scale than this share of a step.
const CLOSEST: f64 = 0.6;
/// The widest gap between two numbers, as a share of the scale. The scale turns by three quarters of a circle, and from one
/// number to the next it must turn by less than half of one.
const WIDEST: f64 = 0.6;
/// How far a printed number may be from the value where it stands, as a share of the scale.
const ROUGHEST: f64 = 0.000_25;
/// Two shares of a scale that differ by less are the same, because sums of fractions are never exact.
pub const SAME: f64 = 1e-9;

/// A tick of a scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// Where it stands, from 0 at the low end of the scale to 1 at the high one.
    pub share: f64,
    /// The number beside it.
    pub label: Option<String>,
}

/// A number written out in full with this many digits after the point.
pub fn printed(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    match text.strip_prefix('-') {
        // No minus sign on what rounds to zero.
        Some(size) if size.contains(|c: char| ('1'..='9').contains(&c)) => format!("\u{2212}{size}"),
        Some(size) => size.into(),
        None => text,
    }
}

/// A number with as few digits after the point as keep it this close.
fn shortest(value: f64, within: f64) -> String {
    let digits = (0..17).find(|&digits| (rounded(value, digits) - value).abs() <= within);
    printed(value, digits.unwrap_or(17))
}

fn rounded(value: f64, digits: usize) -> f64 {
    format!("{value:.digits$}").parse().unwrap_or(value)
}

/// How many digits after the point the figure of a gauge gets: a thousandth of the scale or coarser, and no finer than a tenth
/// of the band's half-width (docs/direction/30, section 2.3), but never less than whole numbers.
pub fn digits(long: f64, band: [f64; 2]) -> usize {
    let finest = (long / 1000.0).max((band[1] - band[0]) / 20.0);
    (-finest.log10()).floor().max(0.0) as usize
}

/// The ticks of a scale from the low end to the high one: numbers at both ends and at multiples of a round step between them.
/// Of the steps whose numbers fit, it takes one that ends evenly at both ends if there is one, and then the finest.
/// `fits` says whether these numbers have room beside each other, and `apart` is the least distance of two ticks as a share of
/// the scale. Nothing if no step fits.
pub fn ticks([low, high]: [f64; 2], apart: f64, fits: impl Fn(&[Tick]) -> bool) -> Option<Vec<Tick>> {
    let long = high - low;
    let power = long.log10().floor() as i32;
    let steps = (power - 1..=power).flat_map(|power| STEPS.map(|(step, parts)| (step * 10_f64.powi(power), parts)));
    let is_even = |step: f64| [low, high].iter().all(|end| ((end / step).round() * step - end).abs() < SAME * long);
    let mut steps: Vec<(f64, &[usize])> = steps.collect();
    // Stable, so the finer one stays first.
    steps.sort_by_key(|(step, _)| !is_even(*step));
    steps.into_iter().find_map(|(step, parts)| {
        let numbers = numbers([low, high], step);
        let is_dense = numbers.windows(2).all(|pair| pair[1].share - pair[0].share <= WIDEST);
        (numbers.len() <= MOST && is_dense && fits(&numbers)).then(|| divided(numbers, step / long, parts, apart))
    })
}

/// Both ends and the multiples of a step between them, but for one too close to an end.
fn numbers([low, high]: [f64; 2], step: f64) -> Vec<Tick> {
    let long = high - low;
    let tick = |value: f64| Tick { share: (value - low) / long, label: Some(shortest(value, ROUGHEST * long)) };
    let (first, last) = ((low / step + CLOSEST).ceil() as i64, (high / step - CLOSEST).floor() as i64);
    let between = (first..=last).map(|n| tick(n as f64 * step));
    [tick(low)].into_iter().chain(between).chain([tick(high)]).collect()
}

/// Adds the ticks without a number. They divide the scale from one number to the next into equal parts, so there are none where
/// a step was cut short by an end.
fn divided(numbers: Vec<Tick>, step: f64, parts: &[usize], apart: f64) -> Vec<Tick> {
    let parts = parts.iter().copied().find(|&parts| step / parts as f64 >= apart).unwrap_or(1);
    let small = step / parts as f64;
    let mut all: Vec<Tick> = Vec::new();
    for number in numbers {
        if let Some(from) = all.last().map(|tick| tick.share) {
            let count = ((number.share - from) / small).round();
            if (from + count * small - number.share).abs() < SAME * 100.0 {
                all.extend((1..count as usize).map(|n| Tick { share: from + (number.share - from) * n as f64 / count, label: None }));
            }
        }
        all.push(number);
    }
    all
}
