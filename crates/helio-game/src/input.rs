//! Keys and pointer, turned into what the player asked for this frame.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use helio_session::Controls;
use helio_ui::camera::{Input, SHOTS};

/// What a part of the interface does when it is pressed.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(RelativeCursorPosition)]
pub enum Press {
    Switch,
    Shot(usize),
    Take,
    TakeAtC,
    Benchmark,
    Quality,
    Height,
    FrameRate,
    Sound,
    FullScreen,
    Hide,
}

/// Everything asked for in one frame.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Asked {
    pub controls: Controls,
    pub touched: bool,
    pub next_quality: bool,
    pub next_height: bool,
    pub frame_rate: bool,
    pub hide: bool,
    pub sound: bool,
    /// Play the take, or the one that stays at the observation point.
    pub take: Option<bool>,
    pub benchmark: bool,
    pub stop: bool,
    pub full_screen: bool,
    /// The pointer turns the camera until it is let go.
    looking: bool,
    pointer: Option<Vec2>,
}

const NUMBERS: [KeyCode; 7] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7];

pub fn gather(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    presses: Query<(&Press, &RelativeCursorPosition, &InheritedVisibility)>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut asked: ResMut<Asked>,
) {
    let under = presses.iter().find(|(_, at, seen)| at.cursor_over() && seen.get()).map(|(press, ..)| *press);
    let clicked = buttons.just_pressed(MouseButton::Left).then_some(under).flatten();
    let looking = buttons.pressed(MouseButton::Left) && (asked.looking || buttons.just_pressed(MouseButton::Left) && under.is_none());
    let on = |key: KeyCode, press: Press| keys.just_pressed(key) || clicked == Some(press);
    let axis = |plus: KeyCode, minus: KeyCode| f32::from(u8::from(keys.pressed(plus))) - f32::from(u8::from(keys.pressed(minus)));
    let numbered = NUMBERS.iter().position(|k| keys.just_pressed(*k));
    let pointed = SHOTS.iter().enumerate().map(|(i, _)| i).find(|i| clicked == Some(Press::Shot(*i)));
    let pointer = window.cursor_position();
    let motion = pointer.zip(asked.pointer).map_or(Vec2::ZERO, |(now, before)| now - before);
    let drag = if looking { motion / window.height() } else { Vec2::ZERO };
    let notches = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    // A tap may be shorter than a frame.
    let switch_held =
        keys.pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Space) || buttons.pressed(MouseButton::Left) && !looking && under == Some(Press::Switch);
    let escape = keys.just_pressed(KeyCode::Escape);
    *asked = Asked {
        controls: Controls {
            switch: switch_held,
            stand_down: escape,
            shot: numbered.or(pointed),
            camera: Input {
                drag: [drag.x, drag.y],
                zoom: notches,
                walk: [axis(KeyCode::KeyD, KeyCode::KeyA), axis(KeyCode::KeyE, KeyCode::KeyQ), axis(KeyCode::KeyW, KeyCode::KeyS)],
                fast: keys.pressed(KeyCode::ShiftLeft),
            },
        },
        touched: motion != Vec2::ZERO || notches != 0.0 || keys.get_pressed().next().is_some() || buttons.get_pressed().next().is_some(),
        next_quality: clicked == Some(Press::Quality),
        next_height: clicked == Some(Press::Height),
        frame_rate: on(KeyCode::F3, Press::FrameRate),
        hide: on(KeyCode::KeyH, Press::Hide),
        sound: on(KeyCode::KeyM, Press::Sound),
        take: (on(KeyCode::KeyT, Press::Take).then_some(false)).or((clicked == Some(Press::TakeAtC)).then_some(true)),
        benchmark: clicked == Some(Press::Benchmark),
        stop: escape,
        full_screen: on(KeyCode::KeyF, Press::FullScreen),
        looking,
        pointer,
    };
}

pub fn window(asked: Res<Asked>, mut window: Single<&mut Window, With<PrimaryWindow>>) {
    if asked.full_screen {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}
