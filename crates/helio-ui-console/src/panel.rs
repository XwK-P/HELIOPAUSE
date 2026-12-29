//! A panel: what it was built from, the last view, and what the player has done to it.

use helio_command::{ChannelId, Throw};
use helio_view::console::ConsoleView;

use crate::dial::{FARTHEST, Scale};
use crate::geometry::{Point, Rect};
use crate::layout::{Place, Placed, laid_out};
use crate::lettering::Face;
use crate::lever::bracket;
use crate::mark::{Color, Kind, Mark, Shape};
use crate::scale::SAME;
use crate::sizes::Sizes;
use crate::{Channel, Instrument};

/// The text sizes that a player may choose.
const TEXT: std::ops::RangeInclusive<f64> = 0.75..=2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Guard,
    Switch,
}

/// A place that answers to the player.
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub channel: ChannelId,
    pub part: Part,
    pub place: Rect,
    /// Of a guard, whether it is lifted.
    pub up: Option<bool>,
}

/// Gauges and switches without a window. What it draws follows from what it was built from, the last view, which guards are up
/// and where the focus is, and from nothing else (docs/tech/06, CON-22).
pub struct Panel {
    face: Face,
    size: [f64; 2],
    sizes: Sizes,
    channels: Vec<Channel>,
    /// In the order of the channels.
    placed: Vec<Placed>,
    view: Option<ConsoleView>,
    /// The channels whose guard is lifted.
    lifted: Vec<ChannelId>,
    /// The place in `controls` that has the focus.
    focus: Option<usize>,
}

impl Panel {
    /// A panel of this size in pixels, at a text size setting from 0.75 to 2. The channels come in the order in which the
    /// Procedure uses them.
    ///
    /// # Errors
    /// A sentence that says why no such panel can be built.
    pub fn new(size: [u32; 2], text: f64, channels: Vec<Channel>) -> Result<Panel, String> {
        if !TEXT.contains(&text) {
            return Err(format!("The text size goes from {} to {}, not {text}.", TEXT.start(), TEXT.end()));
        }
        for (n, channel) in channels.iter().enumerate() {
            if channels[..n].iter().any(|other| other.address == channel.address) {
                return Err(format!("The address {} is there twice.", channel.address));
            }
            if channel.name.trim().is_empty() {
                return Err(format!("{} needs a name.", channel.address));
            }
            if let Instrument::Gauge(Scale { ends: [low, high], .. }) = channel.instrument
                && low >= high
            {
                return Err(format!("The scale of {} has to go up, and not from {low} to {high}.", channel.address));
            }
            if matches!(channel.instrument, Instrument::Gauge(scale) if !scale.is_legible()) {
                return Err(format!("Numbers can't tell the two ends of the scale of {} apart, or are too large to be written.", channel.address));
            }
        }
        let (face, size) = (Face::new(), size.map(f64::from));
        let sizes = Sizes::new(size[1], text);
        let placed = laid_out(&face, &channels, size, sizes);
        let placed = placed.ok_or_else(|| format!("These channels don't fit on {} by {} pixels at text size {text}.", size[0], size[1]))?;
        Ok(Panel { face, size, sizes, channels, placed, view: None, lifted: Vec::new(), focus: None })
    }

    /// Shows a new view in place of the last one. It names every channel once.
    ///
    /// # Errors
    /// A sentence that says what is wrong with it. The panel then goes on showing the last one.
    pub fn show(&mut self, view: ConsoleView) -> Result<(), String> {
        let gauges = self.channels.iter().filter(|c| matches!(c.instrument, Instrument::Gauge(_)));
        same_channels(gauges, &view.readings.iter().map(|r| &r.channel).collect::<Vec<_>>())?;
        let switches = self.channels.iter().filter(|c| matches!(c.instrument, Instrument::Switch { .. }));
        same_channels(switches, &view.switches.iter().map(|s| &s.channel).collect::<Vec<_>>())?;
        for channel in &self.channels {
            if let (Instrument::Gauge(scale), Some(reading)) = (channel.instrument, view.readings.iter().find(|r| r.channel == channel.address)) {
                let is_within = |value: f64, past: f64| (-past - SAME..=1.0 + past + SAME).contains(&scale.share(value));
                let [low, high] = reading.band;
                if low > high {
                    return Err(format!("The band of {} has to go up, and not from {low} to {high}.", channel.address));
                }
                if ![reading.plan, low, high].iter().all(|value| is_within(*value, 0.0)) {
                    return Err(format!("The plan of {} and its band have to be on the scale.", channel.address));
                }
                if reading.live.is_some_and(|live| !is_within(live, FARTHEST)) {
                    return Err(format!("The value of {} is more than {FARTHEST} lengths of the scale past an end.", channel.address));
                }
            }
        }
        self.view = Some(view);
        Ok(())
    }

    /// The player points at a place and acts. The control there gets the focus.
    pub fn click(&mut self, at: Point) -> Option<Throw> {
        let hit = self.controls().iter().position(|control| control.place.holds(at))?;
        self.focus = Some(hit);
        self.act(hit, true)
    }

    /// Moves the focus to the next control, and from the last one to the first.
    pub fn next(&mut self) {
        let count = self.controls().len();
        self.focus = (count > 0).then(|| self.focus.map_or(0, |focus| (focus + 1) % count));
    }

    /// The input that accepts. It acts on the control with the focus, but never throws a switch that has a guard.
    pub fn accept(&mut self) -> Option<Throw> {
        self.act(self.focus?, false)
    }

    fn act(&mut self, control: usize, is_pointed_at: bool) -> Option<Throw> {
        let Control { channel, part, .. } = self.controls().swap_remove(control);
        let is_up = self.lifted.contains(&channel);
        if part == Part::Guard {
            if is_up {
                self.lifted.retain(|other| *other != channel)
            } else {
                self.lifted.push(channel)
            }
            return None;
        }
        let is_guarded = self.channels.iter().any(|c| c.address == channel && c.instrument == Instrument::Switch { is_guarded: true });
        // Without a view nobody knows which position is the other one.
        let on = self.ordered(&channel)?;
        (!is_guarded || is_up && is_pointed_at).then_some(Throw { channel, to: !on })
    }

    /// The position that the last view gives for a switch.
    fn ordered(&self, channel: &ChannelId) -> Option<bool> {
        self.view.as_ref()?.switches.iter().find(|s| s.channel == *channel).map(|s| s.on)
    }

    /// Every place that answers to the player, in the order in which the focus goes through them.
    pub fn controls(&self) -> Vec<Control> {
        let mut controls = Vec::new();
        for (channel, placed) in self.channels.iter().zip(&self.placed) {
            let Place::Switch(lever) = &placed.place else { continue };
            let control = |part, place, up| Control { channel: channel.address.clone(), part, place, up };
            controls.extend(lever.guard.map(|place| control(Part::Guard, place, Some(self.lifted.contains(&channel.address)))));
            controls.push(control(Part::Switch, lever.switch, None));
        }
        controls
    }

    /// The control that answers to the input that accepts.
    pub fn focus(&self) -> Option<Control> {
        self.focus.map(|focus| self.controls().swap_remove(focus))
    }

    /// Everything drawn, the lowest first.
    pub fn marks(&self) -> Vec<Mark> {
        let ground = Rect { left: 0.0, top: 0.0, width: self.size[0], height: self.size[1] };
        let mut marks = vec![Mark { of: None, kind: Kind::Ground, shape: Shape::Fill(ground), color: Color::Ground }];
        for (Channel { address, .. }, placed) in self.channels.iter().zip(&self.placed) {
            let name =
                |line: &crate::lettering::Line| Mark { of: Some(address.clone()), kind: Kind::Text, shape: Shape::Text(line.clone()), color: Color::Ink };
            marks.extend(placed.name.iter().map(name));
            match &placed.place {
                Place::Gauge { dial, pivot } => {
                    marks.extend(dial.fixed(address, *pivot));
                    let reading = self.view.as_ref().and_then(|view| view.readings.iter().find(|r| r.channel == *address));
                    marks.extend(reading.into_iter().flat_map(|reading| dial.live(&self.face, *pivot, reading)));
                }
                Place::Switch(lever) => {
                    let on = self.ordered(address);
                    marks.extend(lever.plate(&self.face, address, on));
                    marks.extend(on.map(|on| lever.lever(address, on)));
                    marks.extend(lever.guard(&self.face, address, self.lifted.contains(address)));
                }
            }
        }
        marks.extend(self.focus().map(|control| bracket(&control.channel, control.place, self.sizes)));
        marks
    }
}

/// Whether these addresses are those of the channels, each once and in any order.
fn same_channels<'a>(channels: impl Iterator<Item = &'a Channel>, named: &[&ChannelId]) -> Result<(), String> {
    let wanted: Vec<&ChannelId> = channels.map(|c| &c.address).collect();
    if let Some(unknown) = named.iter().find(|address| !wanted.contains(address)) {
        return Err(format!("The panel has no channel {unknown} of this kind."));
    }
    match wanted.iter().find(|address| named.iter().filter(|other| other == address).count() != 1) {
        Some(address) => Err(format!("A view names every channel once, and this one doesn't do so with {address}.")),
        None => Ok(()),
    }
}
