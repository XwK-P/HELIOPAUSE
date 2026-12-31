//! Keeps what is on screen in step with the session. Text changes only when its words do, because
//! every change costs a layout.

use bevy::prelude::*;
use bevy::ui::{RelativeCursorPosition, UiScale};
use bevy::window::PrimaryWindow;
use helio_audio::Range;
use helio_ui::camera::SHOTS;
use helio_ui::gauges::gauges;
use helio_ui::picture_size::HEIGHTS;
use helio_ui::switch::{refusal, test_clock};

use super::build::{
    CAPTION_HEIGHTS, CaptionRow, CaptionWords, GUARD_HEIGHT, Group, Guard, Lever, Line, STRIP, STRIP_PIXELS, STRIP_TAKES, Slit, StripImage, Veil,
};
use super::style::{CLEAR, QUIET, ink};
use crate::desk::Desk;
use crate::input::Press;
use crate::picture::Shown;
use crate::recording;

/// The choices go away when nothing has been touched for this long, s.
const REST: f32 = 6.0;

pub fn visibility(desk: Res<Desk>, mut groups: Query<(&Group, &mut Visibility), Without<Slit>>, mut slits: Query<&mut Visibility, With<Slit>>) {
    let s = &desk.session;
    let taking = s.take().is_some();
    let clean = desk.settings.hidden && !taking;
    let playing = s.is_playing() && desk.ready;
    for (group, mut visibility) in &mut groups {
        let shown = match group {
            Group::Preparing => !desk.ready,
            _ if clean || !desk.ready => false,
            Group::Title => playing && !s.face().thrown() && s.view().clock.is_none(),
            Group::Caption => s.caption().is_some() && desk.fade < 1.0,
            Group::Switch => playing,
            Group::Strip => desk.fade < 1.0,
            Group::Choices => playing && desk.idle < REST,
            Group::FrameRate => desk.settings.frame_rate || taking || s.benchmark().is_some(),
        };
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut visibility in &mut slits {
        visibility.set_if_neq(if desk.slit { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// A narrower place at the foot of a take would break lines too often, points.
const FOOT_ROOM: f32 = 560.0;

/// Letters in the longest caption that stays on one line.
const LONG_CAPTION: usize = 36;

/// In a take, captions go to the foot of the picture, in lines short enough to stay clear of the strip. In a
/// window too narrow for that they stay above it.
pub fn caption_place(
    desk: Res<Desk>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut row: Single<&mut Node, (With<CaptionRow>, Without<CaptionWords>)>,
    mut words: Single<&mut Node, With<CaptionWords>>,
) {
    let room = (window.width() / scale.0 - 2.0 * (STRIP_TAKES + 14.0)).floor();
    let low = desk.session.take().is_some() && room >= FOOT_ROOM;
    let bottom = px(CAPTION_HEIGHTS[low as usize]);
    if row.bottom != bottom {
        row.bottom = bottom;
    }
    let widest = if low { px(room) } else { percent(94) };
    if words.max_width != widest {
        words.max_width = widest;
    }
}

/// A long caption breaks after its first sentence and not wherever its line is full.
fn broken(line: &str) -> String {
    if line.len() > LONG_CAPTION { line.replacen(". ", ".\n", 1) } else { line.to_owned() }
}

pub fn texts(desk: Res<Desk>, time: Res<Time>, mut since: Local<f32>, mut lines: Query<(&Line, &mut Text, &mut Node)>) {
    *since += time.delta_secs();
    // The frame rate is read, not watched.
    let slow = *since > 0.5;
    if slow {
        *since = 0.0;
    }
    let s = &desk.session;
    let dials = gauges(s.view());
    let marks = s.strip().marks();
    for (line, mut text, mut node) in &mut lines {
        let words = match *line {
            Line::Speaker => s.caption().map_or("", |c| c.speaker.title()).to_owned(),
            Line::Caption => s.caption().map_or(String::new(), |c| broken(&c.line)),
            Line::Prompt => refusal(s.view()).unwrap_or(s.face().prompt()).to_owned(),
            Line::Button => s.face().button().to_owned(),
            Line::Pressure => dials[0].to_string(),
            Line::Gauge(i) => dials[i].to_string(),
            Line::Clock => test_clock(s.view()).unwrap_or_default(),
            Line::Quality => match desk.quality_to_come() {
                Some(name) => format!("Quality: {name}, after this test"),
                None => format!("Quality: {}", desk.quality_name()),
            },
            Line::Height => format!("Picture: {} lines", HEIGHTS[desk.settings.height]),
            Line::Sound => format!("Sound: {}   M", on(desk.settings.sound)),
            Line::Range => match desk.settings.range {
                Range::Wide => "Heard on: headphones",
                Range::Medium => "Heard on: speakers",
                Range::Narrow => "Heard on: small speakers",
            }
            .to_owned(),
            Line::ReducedMotion => format!("Reduced motion: {}", on(s.rig.still)),
            Line::ReducedFlash => format!("Reduced flash: {}", on(desk.settings.reduced_flash)),
            Line::FrameRate if slow => match (&desk.options.save_frames, desk.recent.summary()) {
                (Some(_), _) => format!("recorded one by one, {} frames a second", recording::RATE),
                (None, Some(r)) => {
                    format!("{}{r}", s.benchmark().map_or(String::new(), |b| format!("Benchmark {:.0}%, Esc stops it     ", b.progress() * 100.0)))
                }
                (None, None) => continue,
            },
            Line::FrameRate => continue,
            Line::Mark(i) => {
                let Some((seconds, along)) = marks.get(i) else {
                    set(&mut text, String::new());
                    continue;
                };
                let left = px(along * STRIP[0] + 5.0);
                if node.left != left {
                    node.left = left;
                }
                if *seconds == 0 { "0 s".to_owned() } else { seconds.to_string() }
            }
        };
        set(&mut text, words);
    }
}

fn on(yes: bool) -> &'static str {
    if yes { "on" } else { "off" }
}

fn set(text: &mut Mut<Text>, words: String) {
    if text.0 != words {
        text.0 = words;
    }
}

/// The guard turns up on its hinge, so it is seen shorter and above the plate.
pub fn switch(
    desk: Res<Desk>,
    mut guard: Single<&mut Node, With<Guard>>,
    mut lever: Single<&mut Node, (With<Lever>, Without<Guard>)>,
    mut lifted: Local<f32>,
    time: Res<Time>,
) {
    let face = desk.session.face();
    *lifted += (face.guard() - *lifted) * (1.0 - (-time.delta_secs() / 0.05).exp());
    let angle = *lifted * 2.0;
    let (height, top) = (GUARD_HEIGHT * angle.cos().abs().max(0.10), 8.0);
    let top = if angle > std::f32::consts::FRAC_PI_2 { top - height } else { top };
    let lever_top = if face.thrown() { 14.0 } else { 62.0 };
    if guard.height != px(height) || guard.top != px(top) {
        (guard.height, guard.top) = (px(height), px(top));
    }
    if lever.top != px(lever_top) {
        lever.top = px(lever_top);
    }
}

/// Twenty times in a second of the scene, however fast a benchmark lets it pass, or of the computer's clock while the scene
/// stands still.
pub fn strip(desk: Res<Desk>, shown: Res<Shown>, time: Res<Time>, mut since: Local<f32>, image: Single<&StripImage>, mut images: ResMut<Assets<Image>>) {
    *since += if shown.dt > 0.0 { shown.dt } else { time.delta_secs() };
    if *since < 0.05 {
        return;
    }
    *since = 0.0;
    let size = STRIP.map(|v| (v * STRIP_PIXELS) as usize);
    if let Some(mut image) = images.get_mut(&image.0)
        && let Some(pixels) = &mut image.data
    {
        desk.session.strip().draw(pixels, size, STRIP_PIXELS);
    }
}

pub fn veil(desk: Res<Desk>, mut veil: Single<&mut BackgroundColor, With<Veil>>) {
    let color = Color::BLACK.with_alpha(desk.fade);
    if veil.0 != color {
        veil.0 = color;
    }
}

/// The camera in use is bright, and so is whatever the pointer rests on.
pub fn cameras(desk: Res<Desk>, mut presses: Query<(&Press, &RelativeCursorPosition, &mut TextColor)>) {
    for (press, at, mut color) in &mut presses {
        let in_use = matches!(press, Press::Shot(i) if desk.session.rig.shot() == Some(*i));
        color.set_if_neq(TextColor(ink(if in_use || at.cursor_over() { CLEAR } else { QUIET })));
    }
    debug_assert!(SHOTS.len() < 10, "the number keys reach every camera");
}
