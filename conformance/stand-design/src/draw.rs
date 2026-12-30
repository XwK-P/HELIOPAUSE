//! Seeded drafts for CON-24.

use std::collections::BTreeMap;

use helio_content::{ChannelKind, Chosen, Offered, OpenPart, Range, Solve};

use crate::article::{Change, family, names, part, range};

/// A plain generator, the same on every machine (SplitMix64).
pub struct Random(u64);

impl Random {
    /// Neighboring seeds have nothing in common.
    pub fn new(seed: u64) -> Random {
        Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66_D001_D1CE)
    }

    pub fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// One of so many.
    pub fn below(&mut self, count: usize) -> usize {
        usize::try_from(self.word() % count as u64).expect("it is less than the count")
    }

    /// From 0 up to 1.
    pub fn share(&mut self) -> f64 {
        (self.word() >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn coin(&mut self) -> bool {
        self.word() & 1 == 1
    }

    /// A step inside this range. `near` a value it is between half and twice that. Otherwise it may be anywhere, and one in eight is an end.
    fn steps(&mut self, range: &Range, near: Option<i64>) -> i64 {
        let share = self.share();
        let free = match near {
            Some(value) => value as f64 * 2_f64.powf(2.0 * share - 1.0),
            None => match self.below(16) {
                0 => range.min as f64,
                1 => range.max as f64,
                // By its logarithm, so that small values come up as often as large ones.
                _ => (range.min as f64 + 1.0) * ((range.max as f64 + 1.0) / (range.min as f64 + 1.0)).powf(share) - 1.0,
            },
        };
        (free.round() as i64).max(range.min).min(range.max) // not a limit: a draft on its steps, inside the range
    }
}

/// A part with every value drawn, starting from `supplied`. `near` keeps each number between half and twice the supplied one, where most
/// designs close. Numbers that a family sizes by itself are left to it in half of the drafts, and so are the sensors of each channel.
pub fn draft(random: &mut Random, id: &str, supplied: &[Change], near: bool) -> OpenPart {
    let family = family(id);
    let from = part(id, supplied);
    let mut drawn = OpenPart { family: id.into(), ..OpenPart::default() };
    // Names first, because ranges hang on them. In the same order for every number of names.
    for parameter in &family.parameters {
        if let Some(Offered::OneOf { names: offered, .. }) = family.offers(&parameter.name, &names(family, &drawn.values)) {
            let name = offered[random.below(offered.len())].clone();
            drawn.values.insert(parameter.name.clone(), Chosen::Name(name));
        }
    }
    for parameter in &family.parameters {
        if drawn.values.contains_key(&parameter.name) {
            continue;
        }
        let range = range(family, &drawn.values, &parameter.name);
        let stands = match from.values.get(&parameter.name) {
            Some(Chosen::Steps(steps)) => Some(*steps),
            _ => range.default,
        };
        let sized = ["wall_thickness", "barrel_skin", "dome_skin"].contains(&parameter.name.as_str());
        if sized && random.coin() {
            drawn.solve.insert(parameter.name.clone(), Solve::Auto);
            continue;
        }
        // A skin on `auto` has no number to be near to. The thinnest sheet is where the supplied one stands.
        let steps = random.steps(range, near.then(|| stands.unwrap_or(range.min)));
        drawn.values.insert(parameter.name.clone(), Chosen::Steps(steps));
    }
    for channel in &family.channels {
        let ChannelKind::Measured { sensors: Some(sensors), .. } = &channel.kind else { continue };
        if random.coin() {
            let more = random.below(usize::from(sensors.max - sensors.min) + 1);
            drawn.sensors.insert(channel.name.clone(), sensors.min + u8::try_from(more).expect("no more than there may be"));
        }
    }
    drawn
}

/// Every value of a part that isn't in its range, isn't offered or is missing, and every one that the family doesn't have.
pub fn misplaced(id: &str, values: &BTreeMap<String, Chosen>) -> Vec<String> {
    let family = family(id);
    let fits = |name: &str| match (family.offers(name, values), values.get(name)) {
        (Some(Offered::Range(range)), Some(Chosen::Steps(steps))) => (range.min..=range.max).contains(steps), // not a limit: the range is the family's
        (Some(Offered::OneOf { names, .. }), Some(Chosen::Name(name))) => names.contains(name),
        _ => false,
    };
    let odd = family.parameters.iter().map(|parameter| &parameter.name).filter(|name| !fits(name));
    let unknown = values.keys().filter(|name| !family.parameters.iter().any(|parameter| parameter.name == **name));
    odd.chain(unknown).cloned().collect()
}

/// The answers for the numbers from 0 up to a count, worked out side by side and in the order of the numbers.
///
/// # Panics
/// If one of them does.
pub fn each<T: Send>(count: u64, work: impl Fn(u64) -> T + Sync) -> Vec<T> {
    // Four for a machine that doesn't say how many it has.
    let threads = std::thread::available_parallelism().map_or(4, usize::from) as u64; // not a limit: how many work side by side
    let mut all: Vec<(u64, T)> = std::thread::scope(|scope| {
        let work = &work;
        let hands: Vec<_> =
            (0..threads).map(|hand| scope.spawn(move || (0..count).filter(|n| n % threads == hand).map(|n| (n, work(n))).collect::<Vec<_>>())).collect();
        hands.into_iter().flat_map(|hand| hand.join().expect("a draft could be worked out")).collect()
    });
    all.sort_by_key(|(n, _)| *n);
    all.into_iter().map(|(_, answer)| answer).collect()
}
