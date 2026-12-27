//! CON-20 and CON-21: everything on a panel is drawn where a person takes it for what it is.

use std::cmp::Ordering;

use conformance_ground::Dice;
use conformance_ground::gauge::Dial;
use conformance_ground::panel::{Gauge, Lettering, Panel, Rect, Shown, around};
use conformance_ground::program::numbers;
use conformance_register::{report, smallest};

use super::{SCREEN, everywhere, open, view};

/// Where each channel of a panel is. All of these come with an address.
pub struct Places {
    /// Pivot and radius of each gauge.
    dials: Vec<(String, [f64; 2], f64)>,
    ticks: Vec<(String, Rect)>,
    controls: Vec<(String, Rect)>,
}

impl Places {
    pub fn of(shown: &Shown, panel: &Panel) -> Places {
        let dial = |g: &Gauge| {
            let Dial { pivot, radius, .. } = Dial::of(shown, &g.address);
            (g.address.clone(), pivot, radius)
        };
        let ticks = |g: &Gauge| shown.lines(&g.address, "tick").into_iter().map(|line| (g.address.clone(), around(line))).collect::<Vec<_>>();
        Places {
            dials: panel.gauges.iter().map(dial).collect(),
            ticks: panel.gauges.iter().flat_map(ticks).collect(),
            controls: shown.controls.iter().map(|c| (c.address.clone(), c.rect)).collect(),
        }
    }

    /// Whether something here is nearer to the dial or the controls of its own channel than to a tick or a control of another one.
    pub fn is_beside(&self, rect: Rect, address: &str) -> bool {
        let dials = self.dials.iter().filter(|(of, ..)| of == address).map(|(_, pivot, radius)| rect.away(*pivot) - radius);
        let controls = |own: bool| self.controls.iter().filter(move |(of, _)| (of == address) == own).map(|(_, control)| rect.apart(*control));
        let ticks = self.ticks.iter().filter(|(of, _)| of != address).map(|(_, tick)| rect.apart(*tick));
        smallest(dials.chain(controls(true))) < smallest(ticks.chain(controls(false))) // not a limit: which of the two is nearer
    }

    /// Dials that lie over another dial or over a control.
    fn covered(&self) -> usize {
        let count = |(n, (_, pivot, radius)): (usize, &(String, [f64; 2], f64))| {
            let from = |[x, y]: [f64; 2]| (pivot[0] - x).hypot(pivot[1] - y);
            let touches = |(_, p, r): &&(String, [f64; 2], f64)| from(*p) < radius + r; // not a limit: whether two circles meet
            let hides = |(_, rect): &&(String, Rect)| rect.away(*pivot) < *radius; // not a limit: whether a control lies on a dial
            self.dials[..n].iter().filter(touches).count() + self.controls.iter().filter(hides).count()
        };
        self.dials.iter().enumerate().map(count).sum()
    }
}

/// How much sizes grow, as a share in percent of the growth of the text size from its default to this one.
pub fn growth(default: &[f64], now: &[f64], text: f64) -> Vec<f64> {
    if default.len() != now.len() {
        return vec![f64::NAN];
    }
    default.iter().zip(now).map(|(default, now)| (now / default - 1.0) / (text - 1.0) * 100.0).collect()
}

/// How many of these sizes are not larger than before. One that is missing isn't.
pub fn still(small: &[f64], large: &[f64]) -> usize {
    let grew = |(small, large): &(&f64, &f64)| large.partial_cmp(small) == Some(Ordering::Greater); // not a limit: whether it is larger at all
    small.len().abs_diff(large.len()) + small.iter().zip(large).filter(|pair| !grew(pair)).count()
}

/// Lines that nobody can see, because they leave the panel or are shorter than a pixel, a needle because it doesn't get halfway
/// to the ticks, and anything because something else is drawn over it.
fn unseen(shown: &Shown, panel: &Panel) -> usize {
    let is_short = |line: Rect| line.width.hypot(line.height) < 1.0; // not a limit: whether it covers a pixel
    let cannot_be_seen = |line: Rect| is_short(line) || !line.lies_on(SCREEN);
    let lines = shown.marks.iter().filter(|m| !m["line"].is_null()).filter(|m| cannot_be_seen(around(numbers(&m["line"])))).count();
    let stubs = |g: &Gauge| {
        let dial = Dial::of(shown, &g.address);
        shown.lines(&g.address, "needle").into_iter().filter(|&needle| !dial.is_long(needle)).count()
    };
    lines + panel.gauges.iter().map(stubs).sum::<usize>() + shown.hidden()
}

/// Lettering of a channel that stands nearer to another one. A guard that is up may have left its name behind, so it is enough
/// to be beside its channel either now or while the guards are `down`.
fn astray(shown: &Shown, now: &Places, down: &Places) -> usize {
    let strays = |l: &&Lettering| l.of.as_str().is_some_and(|address| ![now, down].iter().any(|places| places.is_beside(l.rect, address)));
    let all = shown.lettering();
    let astray: Vec<&Lettering> = all.iter().filter(strays).collect();
    if let Some(first) = astray.first() {
        println!("{:?} of {} stands beside another channel", first.words, first.of);
    }
    astray.len()
}

#[test]
fn everything_stands_where_it_belongs() {
    let (mut dice, mut wrong) = (Dice(25), 0);
    for (set, text) in everywhere() {
        let (mut panel, first) = open(set, text);
        let mut shown = vec![first];
        for _ in 0..5 {
            let view = view(&mut dice, &panel);
            shown.push(panel.view(&view));
        }
        let last = panel.step();
        shown.push(panel.lift(last));
        let down = Places::of(&shown[0], &panel);
        for now in &shown {
            let places = Places::of(now, &panel);
            wrong += unseen(now, &panel) + astray(now, &places, &down) + places.covered();
        }
    }
    report("CON-20", "names, units, dials and lines on the first panel that stand beside another channel, lie over a dial or can't be seen", wrong as f64);
}
