//! Where everything on a panel goes. Channels stand in the order of use, from left to right and then down, as they are read
//! (docs/direction/30, section 4.3). So a switch is beside the gauges that come before and after it.

use std::ops::Range;

use crate::dial::Dial;
use crate::geometry::Point;
use crate::lettering::{Face, Line, narrowest, wrapped};
use crate::lever::Lever;
use crate::sizes::Sizes;
use crate::{Channel, Instrument};

// Gaps in pixels at 1080 lines and the default text size.
/// Around the panel, and between two channels in a row.
const EDGE: f64 = 16.0;
const BETWEEN: f64 = 28.0;
/// From a name to what it names.
const UNDER_NAME: f64 = 14.0;
/// How much nearer a name stands to its own dial or switch than to the row above.
const CLEARER: f64 = 6.0;
/// The radius of a dial on a panel with room for more.
const LARGEST: f64 = 200.0;
const SMALLEST: f64 = 36.0;
/// From line to line of a name, in heights of its capitals.
const LINE: f64 = 1.7;

pub enum Place {
    Gauge { dial: Box<Dial>, pivot: Point },
    Switch(Lever),
}

/// A channel's name, broken into lines, and its gauge or switch.
pub struct Placed {
    pub name: Vec<Line>,
    pub place: Place,
}

/// Why there is no layout with dials of some size.
#[derive(Clone, Copy, PartialEq)]
enum Misfit {
    /// The numbers of a scale have no room around its dial.
    TooSmall,
    /// The panel has no room.
    TooLarge,
}

/// Lays out these channels with dials as large as fit. Nothing if they have no room at all.
pub fn laid_out(face: &Face, channels: &[Channel], size: [f64; 2], sizes: Sizes) -> Option<Vec<Placed>> {
    // It breaks names into more lines only when they have no room in fewer.
    let most = channels.iter().map(|channel| channel.name.split(' ').count()).max().unwrap_or(1);
    let fit = |radius: f64| {
        let dials = dials(face, channels, radius, sizes).ok_or(Misfit::TooSmall)?;
        (1..=most).find_map(|lines| Fit::new(face, channels, dials.clone(), size, sizes, lines)).ok_or(Misfit::TooLarge)
    };
    let (mut small, mut large) = (SMALLEST * sizes.grown, LARGEST * size[1] / 1080.0);
    let mut best = fit(large).ok();
    if best.is_none() {
        // To a quarter of a pixel.
        while large - small > 0.25 {
            let middle = (small + large) / 2.0;
            match fit(middle) {
                Ok(better) => (best, small) = (Some(better), middle),
                Err(Misfit::TooSmall) => small = middle,
                Err(Misfit::TooLarge) => large = middle,
            }
        }
    }
    best.map(|best| best.placed(channels))
}

/// The dials of the gauges among these channels. Nothing if one can't be this small.
fn dials(face: &Face, channels: &[Channel], radius: f64, sizes: Sizes) -> Option<Vec<Option<Dial>>> {
    let dial = |channel: &Channel| match channel.instrument {
        Instrument::Gauge(scale) => Dial::new(face, scale, radius, sizes).map(Some),
        Instrument::Switch { .. } => Some(None),
    };
    channels.iter().map(dial).collect()
}

/// A layout with dials of one size.
struct Fit {
    sizes: Sizes,
    dials: Vec<Option<Dial>>,
    names: Vec<Vec<Line>>,
    /// The room of each channel from side to side.
    widths: Vec<f64>,
    /// The first channel of each row, and one past the last.
    rows: Vec<Range<usize>>,
    /// Between two channels, and beside the first.
    gap: f64,
    /// From the upper edge to the lowest line of the names of the first row, and from row to row.
    first: f64,
    pitch: f64,
    /// From the names to the pivots.
    pivot: f64,
}

impl Fit {
    fn new(face: &Face, channels: &[Channel], dials: Vec<Option<Dial>>, [width, height]: [f64; 2], sizes: Sizes, lines: usize) -> Option<Fit> {
        let of_kind = |is_gauge: bool| channels.iter().zip(&dials).filter(move |(_, dial)| dial.is_some() == is_gauge);
        let words = |is_gauge: bool| of_kind(is_gauge).map(|(channel, _)| narrowest(face, &channel.name, sizes.name, lines)).fold(0.0, f64::max);
        // Every gauge gets the same room, and so does every switch, so that rows stand under each other.
        let gauge = dials.iter().flatten().map(|dial| 2.0 * dial.half).fold(words(true), f64::max);
        let switch = words(false).max(Lever::width(sizes));
        let widths: Vec<f64> = dials.iter().map(|dial| if dial.is_some() { gauge } else { switch }).collect();
        let names = channels.iter().zip(&widths).map(|(channel, width)| wrapped(face, &channel.name, sizes.name, *width)).collect();
        let between = BETWEEN * sizes.grown;
        let rows = rows(&widths, between, width - 2.0 * EDGE * sizes.grown)?;
        let free = |row: &Range<usize>| (width - widths[row.clone()].iter().sum::<f64>()) / (row.len() + 1) as f64;
        let gap = rows.iter().map(free).fold(f64::INFINITY, f64::min);
        let mut fit = Fit { sizes, dials, names, widths, rows, gap, first: 0.0, pitch: 0.0, pivot: 0.0 };
        fit.stack(channels, height).then_some(fit)
    }

    /// Spreads the rows from top to bottom. Whether there is room for them.
    fn stack(&mut self, channels: &[Channel], height: f64) -> bool {
        let grown = self.sizes.grown;
        let above = self.names.iter().map(Vec::len).max().unwrap_or(0) as f64 * LINE * self.sizes.name;
        let down = Dial::line_up(&mut self.dials.iter_mut().flatten().collect::<Vec<_>>());
        let reach = |side: fn(&Dial) -> f64| self.dials.iter().flatten().map(side).fold(0.0, f64::max);
        self.pivot = UNDER_NAME * grown + reach(|dial| dial.up);
        let guards = channels.iter().filter_map(|c| if let Instrument::Switch { is_guarded } = c.instrument { Some(is_guarded) } else { None });
        let levers = guards.map(|is_guarded| UNDER_NAME * grown + Lever::height(self.sizes, is_guarded)).fold(0.0, f64::max);
        let row = above + (self.pivot + down).max(levers);
        let free = height - self.rows.len() as f64 * row;
        // The upper line of a name stands nearer to what it names than to what the row above it holds.
        let line = LINE * self.sizes.name;
        let under = |dial: &Option<Dial>| UNDER_NAME * grown + dial.as_ref().map_or(0.0, |dial| dial.up - dial.radius);
        let own = self.names.iter().zip(&self.dials).map(|(name, dial)| under(dial) + (2 * name.len() - 1) as f64 * line);
        let least = own.fold(0.0, f64::max) - above + CLEARER * grown;
        let gap = (free / (self.rows.len() + 1) as f64).max(least);
        let edge = (free - (self.rows.len().max(1) - 1) as f64 * gap) / 2.0;
        (self.first, self.pitch) = (edge + above, row + gap);
        edge >= EDGE * grown
    }

    fn placed(self, channels: &[Channel]) -> Vec<Placed> {
        let Fit { sizes, dials, names, widths, rows, gap, first, pitch, pivot } = self;
        let mut middles: Vec<Point> = Vec::new();
        for (n, row) in rows.into_iter().enumerate() {
            let mut left = gap;
            for width in &widths[row] {
                middles.push([left + width / 2.0, first + n as f64 * pitch]);
                left += width + gap;
            }
        }
        let mut placed = Vec::new();
        for (((channel, dial), name), [x, y]) in channels.iter().zip(dials).zip(names).zip(middles) {
            let place = match (channel.instrument, dial) {
                (Instrument::Switch { is_guarded }, _) => Place::Switch(Lever::new([x, y + UNDER_NAME * sizes.grown], is_guarded, sizes)),
                (_, Some(dial)) => Place::Gauge { dial: Box::new(dial), pivot: [x, y + pivot] },
                (_, None) => continue,
            };
            placed.push(Placed { name: set_above(name, [x, y], sizes), place });
        }
        placed
    }
}

/// The lines of a name around this middle, the last one just above this height.
fn set_above(lines: Vec<Line>, [x, y]: Point, sizes: Sizes) -> Vec<Line> {
    let below = lines.len();
    let set = |(n, line): (usize, Line)| {
        let width = line.place.width;
        let across = x - line.place.left - width / 2.0;
        line.moved([across, y - ((below - n - 1) as f64 * LINE + (LINE - 1.0) / 2.0) * sizes.name])
    };
    lines.into_iter().enumerate().map(set).collect()
}

/// Breaks channels of these widths into as few rows as fit, and those into about the same width. Nothing if one is too wide
/// for any row.
fn rows(widths: &[f64], between: f64, room: f64) -> Option<Vec<Range<usize>>> {
    let filled = |room: f64| {
        let (mut rows, mut from, mut used) = (Vec::new(), 0, 0.0);
        for (n, width) in widths.iter().enumerate() {
            if n > from && used + between + width > room {
                rows.push(from..n);
                (from, used) = (n, *width);
            } else {
                used += width + if n > from { between } else { 0.0 };
            }
        }
        rows.push(from..widths.len());
        rows
    };
    if widths.iter().any(|width| *width > room) {
        return None;
    }
    let fewest = filled(room);
    // The narrowest limit that still needs no more rows is the width of some run of channels.
    let runs = (0..widths.len()).flat_map(|from| (from + 1..=widths.len()).map(move |to| from..to));
    let long = |run: Range<usize>| widths[run.clone()].iter().sum::<f64>() + (run.len() - 1) as f64 * between;
    let widest = widths.iter().copied().fold(0.0, f64::max);
    let limits = runs.map(long).filter(|limit| *limit >= widest && *limit <= room && filled(*limit).len() == fewest.len());
    Some(filled(limits.fold(room, f64::min)))
}
