//! What every channel reads and where every control stands at each moment of a firing.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use helio_math::{clamp, exp, lerp, max, sin};
use helio_record::{Band, ChannelId, ObjectId, Phrase, SampleBlock, Value};
use helio_time::SimTime;
use helio_view::console::{Annunciator, Channel, ConsoleView, Control, ControlKind, Level, Line, LineId, LinePoint, Lit, Live, Reading, Strip, TestState};

use crate::article::{BAR, RPM, STAND, article};
use crate::{Recording, length, moment, panels, steps};

/// The rated numbers.
const CHAMBER: f64 = 16.0 * BAR;
const SPEED: f64 = 9_944.0 * RPM;
const AIR: f64 = 1.013 * BAR;
const G: f64 = 9.806_65;

/// How far something has come that begins at `from` and takes about `takes` seconds.
fn since(t: f64, from: f64, takes: f64) -> f64 {
    if t < from { 0.0 } else { 1.0 - exp(-3.0 * (t - from) / takes) }
}

/// The chamber pressure as a share of the rated one, with the overshoot of the start.
fn flame(t: f64, ends: f64) -> f64 {
    let up = since(t, 0.6, 0.8) * (1.0 + 0.09 * exp(-(t - 1.6) * (t - 1.6) / 0.1));
    if t < ends { up } else { exp(-(t - ends) / 0.25) }
}

/// What the plan expects of a channel, or what happens. The two differ by nothing but the end of the flame, the oxygen and what a
/// sensor adds. Nothing for a control.
fn value(recording: Recording, channel: &str, t: f64) -> Option<f64> {
    let ends = recording.times().flame_ends;
    let on = flame(t, ends);
    let races = recording == Recording::LostEngine && (59.05..59.1).contains(&t);
    let filled = clamp((t + 209.0) / 156.0, 0.0, 1.0);
    let burned = clamp(t - 0.6, 0.0, ends - 0.6);
    let pressed = since(t, -3.0, 2.0) * (1.0 - since(t, ends + 4.0, 4.0));
    let gas = |set: f64| lerp(AIR, set, pressed);
    let cold = 95.0 + 190.0 * exp(-(t + 209.0) / 28.0);
    let hot = |steady: f64, takes: f64| 293.0 + (steady - 293.0) * since(t, 0.6, takes) * (1.0 - since(t, ends, 25.0));
    let valve = |opens: f64, takes: f64| clamp((t - opens) / takes, 0.0, 1.0) * (1.0 - clamp((t - ends) / 0.4, 0.0, 1.0));
    let (part, name) = channel.split_once('.')?;
    Some(match (part, name) {
        ("engine", "chamber_pc") => max(AIR, CHAMBER * on),
        ("engine", "oxygen_flow") => 25.4 * on + if t > -208.0 && t < 0.0 { 0.15 } else { 0.0 },
        ("engine", "fuel_flow") => 19.5 * on,
        ("engine", "pump_speed") => SPEED * if races { 1.25 } else { on * (1.0 - 0.02 * on) + 0.02 * on },
        ("engine", "oxygen_inlet") => gas(2.4 * BAR) + 0.45 * BAR * filled,
        ("engine", "fuel_inlet") => gas(2.2 * BAR) + 0.25 * BAR * filled,
        ("engine", "oxygen_pump_outlet" | "oxygen_manifold") => max(AIR, 20.9 * BAR * on),
        ("engine", "fuel_pump_outlet") => max(AIR, 26.0 * BAR * on),
        ("engine", "fuel_manifold") => max(AIR, 20.9 * BAR * on),
        ("engine", "turbine_temp") => hot(720.0, 2.0),
        ("engine", "throat_wall_temp") => hot(810.0, 3.0),
        ("engine", "nozzle_wall_temp") => hot(640.0, 4.0),
        ("engine", "coolant_temp") => hot(348.0, 3.0),
        ("engine", "pump_temp") => cold,
        ("engine", "vibration") => 6.0 * G * on,
        ("engine", "peroxide_level") => 1.0 - 0.0133 * burned,
        ("engine", "oxygen_valve" | "fuel_valve") => valve(0.2, 0.3),
        ("engine", "turbine_valve") => valve(0.0, 0.2),
        ("oxygen", "gas_pressure" | "gas_gauge") => gas(2.4 * BAR),
        ("oxygen", "level") => max(0.0, 0.97 * filled - 0.0164 * burned),
        ("oxygen", "liquid_temp") => 91.0,
        ("alcohol", "gas_pressure" | "gas_gauge") => gas(2.2 * BAR),
        ("alcohol", "level") => max(0.0, 0.97 * filled - 0.0158 * burned),
        ("alcohol", "liquid_temp") => 293.0,
        ("oxygen" | "alcohol", "vent_position") => 1.0 - valve(-3.0, 0.5),
        ("stand", "thrust") => 93.8e3 * on,
        ("stand", "outside_pressure") => AIR,
        ("stand", "outside_temp" | "air_thermometer") => 293.0,
        ("stand", "nitrogen_pressure" | "nitrogen_gauge") => 200.0 * BAR - 3.4 * BAR * pressed,
        ("stand", "deluge_flow") => 180.0 * since(t, -5.0, 2.0) * (1.0 - since(t, ends + 4.0, 2.0)),
        _ => return None,
    })
}

/// What a sensor adds, as a share of its scale. It returns after a while, and no one should see that.
fn ripple(t: f64, channel: &Channel) -> f64 {
    let own = channel.address.as_str().bytes().fold(0.0, |sum, byte| sum * 1.7 % 11.0 + f64::from(byte) * 0.1);
    channel.scale[1] * 0.0015 * (sin(23.0 * t + own) + sin(57.3 * t + 2.0 * own))
}

/// After the pumps have burst nothing on the engine answers any more.
fn is_silent(recording: Recording, channel: &Channel, t: f64) -> bool {
    recording == Recording::LostEngine && t >= 59.1 && channel.address.as_str().starts_with("engine.")
}

fn read(recording: Recording, channel: &Channel, t: f64) -> Option<f64> {
    if channel.sensors == 0 || is_silent(recording, channel, t) {
        return None;
    }
    let true_value = value(recording, channel.address.as_str(), t)?;
    Some(if channel.name == "level" || channel.name.contains("valve") { true_value } else { true_value + ripple(t, channel) })
}

/// The half width of a band, as a share of the rated value.
const HALF: f64 = 0.02;

fn band(channel: &Channel, planned: f64) -> Band {
    let half = HALF * channel.scale[1];
    Band { low: planned - half, high: planned + half }
}

fn reading(recording: Recording, channel: &Channel, t: f64) -> Option<Reading> {
    let planned = value(recording, channel.address.as_str(), t)?;
    let live = match read(recording, channel, t) {
        Some(number) => Live::Value(number.into()),
        None => match read(recording, channel, 59.09) {
            Some(last) if t < 59.6 => Live::Old(last.into()),
            _ => Live::NoReading,
        },
    };
    let warning = match channel.address.as_str() {
        "engine.chamber_pc" => [None, Some(1.2 * CHAMBER)],
        "engine.pump_speed" => [None, Some(1.2 * SPEED)],
        "engine.throat_wall_temp" => [None, Some(1100.0)],
        "oxygen.gas_pressure" => [None, Some(2.9 * BAR)],
        "alcohol.gas_pressure" => [None, Some(2.7 * BAR)],
        _ => [None, None],
    };
    let caution = warning.map(|limit| limit.map(|limit| 0.95 * limit));
    Some(Reading { channel: channel.address.clone(), live, planned: Some(planned), band: Some(band(channel, planned)), caution, warning })
}

/// When the run last moved a control, if it did. The other settings stand at the values of the plan already, so it moves only the two
/// loads. An engine that is lost gets no order to stop.
fn moved(recording: Recording, address: &str, t: f64) -> Option<SimTime> {
    let ends = recording.times().flame_ends;
    let orders: &[f64] = match address {
        "stand.oxygen_load" | "stand.alcohol_load" => &[-210.0],
        "oxygen.gas_supply" | "alcohol.gas_supply" | "oxygen.vent" | "alcohol.vent" => &[-3.0, ends + 4.0],
        "oxygen.feed_valve" => &[-209.0, ends + 4.0],
        "alcohol.feed_valve" => &[-2.0, ends + 4.0],
        "stand.oxygen_fill" | "stand.alcohol_fill" => &[-209.0, -10.0],
        "stand.deluge" => &[-5.0, ends + 4.0],
        "engine.start" => &[0.0],
        "engine.shutdown" if recording == Recording::FirstFiring => &[ends],
        _ => &[],
    };
    orders.iter().rfind(|at| **at <= t).map(|last| moment(recording.zero(), *last))
}

/// Where the run has set each control by now.
fn controls(recording: Recording, channels: &[Channel], t: f64) -> Vec<Control> {
    let ends = recording.times().flame_ends;
    let between = |from: f64, to: f64, inside: &'static str, outside: &'static str| Value::from(if (from..to).contains(&t) { inside } else { outside });
    let stands_at = |address: &str| -> Option<Value> {
        Some(match address {
            "engine.throttle" => 1.0.into(),
            "engine.mixture_trim" => 0.0.into(),
            "engine.igniter_delay" => (-0.2).into(),
            "oxygen.gas_setting" => (2.4 * BAR).into(),
            "alcohol.gas_setting" => (2.2 * BAR).into(),
            "oxygen.gas_supply" | "alcohol.gas_supply" => between(-3.0, ends + 4.0, "on", "off"),
            "oxygen.vent" | "alcohol.vent" => between(-3.0, ends + 4.0, "shut", "open"),
            "oxygen.feed_valve" => between(-209.0, ends + 4.0, "open", "shut"),
            "alcohol.feed_valve" => between(-2.0, ends + 4.0, "open", "shut"),
            "stand.power" => "on".into(),
            "stand.oxygen_load" => 1560.0.into(),
            "stand.alcohol_load" => 1200.0.into(),
            "stand.oxygen_fill" | "stand.alcohol_fill" => between(-209.0, -10.0, "on", "off"),
            "stand.oxygen_drain" | "stand.alcohol_drain" => "shut".into(),
            "stand.deluge" => between(-5.0, ends + 4.0, "on", "off"),
            _ => return None,
        })
    };
    let control = |channel: &Channel| {
        let stands_at = stands_at(channel.address.as_str());
        let kind = match &stands_at {
            None => ControlKind::Verb,
            Some(Value::Name(_)) => ControlKind::Switch,
            Some(Value::Number(_)) => ControlKind::Setting,
        };
        // The table of docs/design/procedures/04, section 4.2.
        let why = match channel.name.as_str() {
            _ if t >= recording.times().test_ends => Some("refused.stand-locked"),
            "start" if t < recording.times().go => Some("refused.before-the-go"),
            _ => None,
        };
        let refused = why.map(Phrase::new);
        let moved = moved(recording, channel.address.as_str(), t);
        Control { channel: channel.address.clone(), kind, run_wants: stands_at.clone(), stands_at, moved, in_hand: false, refused }
    };
    let is_control = |channel: &&Channel| channel.sensors == 0;
    channels.iter().filter(is_control).map(control).collect()
}

fn annunciators(recording: Recording, t: f64) -> Vec<Annunciator> {
    let lost = recording == Recording::LostEngine && t >= 59.05;
    let names = [("chamber", "engine.chamber_pc"), ("pumps", "engine.pump_speed"), ("throat", "engine.throat_wall_temp"), ("oxygen-level", "oxygen.level")];
    let field = |(name, channel): (&str, &str)| Annunciator {
        name: Phrase::new(&alloc::format!("annunciator.{name}")),
        channels: vec![ChannelId::new(channel)],
        lit: (lost && matches!(name, "pumps" | "oxygen-level")).then(|| Lit {
            level: if name == "pumps" { Level::Warning } else { Level::Caution },
            since: moment(recording.zero(), 59.05),
            acknowledged: false,
            still_past: true,
            words: None,
        }),
    };
    names.map(field).into()
}

/// The predicted trace of a channel. That of 70 s ends where the tank runs dry.
fn line(recording: Recording, channel: &Channel) -> Option<Line> {
    let ends = recording.times().flame_ends;
    let point = |tenths: i32| {
        let t = f64::from(tenths) / 10.0;
        let center = value(recording, channel.address.as_str(), t)?;
        Some(LinePoint { at: length(t), center, band: Some(band(channel, center)) })
    };
    let last = (ends * 10.0) as i32 + 100;
    let points: Option<Arc<[LinePoint]>> = (-100..last).map(point).collect();
    let dry = LineId { part: Some("oxygen".into()), line: helio_record::Quantity::LEFT };
    let past = (recording == Recording::LostEngine).then(|| (length(59.05), dry));
    Some(Line { channel: channel.address.clone(), points: points?, branches: Vec::new(), approximate: false, past })
}

/// Every reading of the last ten seconds before the start until now, ten a second.
fn strip(recording: Recording, channel: &Channel, t: f64) -> Strip {
    let sample = |tenths: i32| {
        let at = f64::from(tenths) / 10.0;
        (moment(recording.zero(), at), read(recording, channel, at))
    };
    let samples = (-100..=(t * 10.0) as i32).map(sample).collect();
    Strip { channel: channel.address.clone(), blocks: vec![Arc::new(SampleBlock { object: STAND, channel: channel.address.clone(), samples })] }
}

pub fn lines(recording: Recording) -> Arc<[Line]> {
    let article = article();
    let measured = article.parts.iter().flat_map(|part| &part.channels).filter(|channel| channel.sensors > 0);
    measured.filter_map(|channel| line(recording, channel)).collect()
}

pub fn strips(recording: Recording, t: f64) -> Vec<Strip> {
    let article = article();
    let measured = article.parts.iter().flat_map(|part| &part.channels).filter(|channel| channel.sensors > 0);
    measured.map(|channel| strip(recording, channel, t)).collect()
}

pub fn console(recording: Recording, t: f64) -> ConsoleView {
    let article = article();
    let times = recording.times();
    let channels: Vec<Channel> = article.parts.iter().flat_map(|part| part.channels.iter().cloned()).collect();
    let state = match t {
        _ if t >= times.test_ends => TestState::Ended,
        _ if t >= times.flame_ends + 4.0 => TestState::RunOver,
        _ => TestState::Running,
    };
    ConsoleView {
        object: ObjectId(STAND.0),
        state,
        test: Some(recording.test()),
        zero: Some(recording.zero()),
        readings: channels.iter().filter(|channel| channel.sensors > 0).filter_map(|channel| reading(recording, channel, t)).collect(),
        controls: controls(recording, &channels, t),
        annunciators: annunciators(recording, t),
        steps: steps::steps(recording, t),
        lines: lines(recording),
        strips: strips(recording, t),
        panel: panels::panel(recording, t),
        kept: None,
        article,
    }
}
