//! The parts and where they sit.

use bevy::asset::RenderAssetUsages;
use bevy::camera::Camera2d;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::camera::CameraRenderGraph;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::Msaa;
use bevy::ui::{BackgroundGradient, ColorStop, LinearGradient, ZIndex};
use helio_ui::camera::SHOTS;

use super::card;
use super::style::{BACKING, CLEAR, FAINT, Fonts, GUARD, QUIET, ink};
use crate::canvas::Canvas;
use crate::input::Press;
use crate::picture::Picture;

/// Text that follows the session.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Speaker,
    Caption,
    Prompt,
    Button,
    Pressure,
    Clock,
    /// One of the other gauges: thrust, pump speed, mixture.
    Gauge(usize),
    FrameRate,
    Quality,
    Height,
    Sound,
    Range,
    ReducedMotion,
    ReducedFlash,
    /// The strip's marks of whole tens of seconds.
    Mark(usize),
}

/// Parts that come and go together.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Title,
    Caption,
    Switch,
    Strip,
    Choices,
    FrameRate,
    Preparing,
}

/// The row that holds the caption, and how high it sits: over the switch, or at the foot of a take, beside the strip.
#[derive(Component)]
pub struct CaptionRow;
#[derive(Component)]
pub struct CaptionWords;
pub const CAPTION_HEIGHTS: [f32; 2] = [286.0, 76.0];
#[derive(Component)]
pub struct Guard;
#[derive(Component)]
pub struct Lever;
#[derive(Component)]
pub struct Veil;
#[derive(Component)]
pub struct Slit;
#[derive(Component)]
pub struct StripImage(pub Handle<Image>);

/// Size of the strip in points, and how many pixels each has.
pub const STRIP: [f32; 2] = [550.0, 92.0];
pub const STRIP_PIXELS: f32 = 2.0;
/// Width of the strip's panel together with its distance from the window's edge.
pub const STRIP_TAKES: f32 = STRIP[0] + 36.0 + 38.0;
/// The switch plate and the guard over it.
pub const PLATE: [f32; 2] = [84.0, 112.0];
pub const GUARD_HEIGHT: f32 = 92.0;
pub const MARKS: usize = 13;

fn at(left: Val, right: Val, top: Val, bottom: Val) -> Node {
    Node { position_type: PositionType::Absolute, left, right, top, bottom, ..default() }
}

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

pub fn build(mut commands: Commands, canvas: Res<Canvas>, fonts: Res<Fonts>, mut images: ResMut<Assets<Image>>) {
    commands.spawn((Camera2d, IsDefaultUiCamera, canvas.0.clone(), Msaa::Off, CameraRenderGraph::new(Picture)));
    commands.spawn((Veil, at(px(0), px(0), px(0), px(0)), BackgroundColor(Color::BLACK), ZIndex(-1)));
    slit(&mut commands);
    commands.spawn((
        Group::Title,
        Node { row_gap: px(6), ..at(px(56), auto(), px(44), auto()) }.stacked(),
        children![fonts.title("HELIOPAUSE", 38.0, CLEAR), fonts.text("The first engine test", 19.0, QUIET)],
    ));
    commands.spawn((
        Group::Preparing,
        Node { width: percent(100), align_items: AlignItems::Center, row_gap: px(14), ..at(px(0), auto(), percent(46), auto()) }.stacked(),
        children![fonts.title("HELIOPAUSE", 38.0, QUIET), fonts.text("Building the test stand", 19.0, QUIET)],
    ));
    caption(&mut commands, &fonts);
    switch(&mut commands, &fonts);
    strip(&mut commands, &fonts, &mut images);
    cameras(&mut commands, &fonts);
    choices(&mut commands, &fonts);
    commands.spawn((Group::FrameRate, Press::FrameRate, at(auto(), px(56), px(48), auto()), children![(Line::FrameRate, fonts.text("", 19.0, QUIET))]));
    card::build(&mut commands, &fonts);
}

trait Stacked {
    fn stacked(self) -> Node;
}

impl Stacked for Node {
    fn stacked(self) -> Node {
        Node { flex_direction: FlexDirection::Column, ..self }
    }
}

/// The bunker's opening: concrete too close and too dark to see, out of focus at its edges.
fn slit(commands: &mut Commands) {
    let shade = |angle: f32| {
        BackgroundGradient::from(LinearGradient::new(
            angle,
            vec![ColorStop::percent(Color::BLACK, 0), ColorStop::percent(Color::BLACK, 84), ColorStop::percent(Color::NONE, 100)],
        ))
    };
    let up = 0.0;
    let down = std::f32::consts::PI;
    commands.spawn((Slit, Visibility::Hidden, ZIndex(-1), Node { height: percent(29), ..at(px(0), px(0), px(0), auto()) }, shade(down)));
    commands.spawn((Slit, Visibility::Hidden, ZIndex(-1), Node { height: percent(24), ..at(px(0), px(0), auto(), px(0)) }, shade(up)));
}

fn caption(commands: &mut Commands, fonts: &Fonts) {
    let words = Node { padding: UiRect::axes(px(22), px(12)), align_items: AlignItems::Center, max_width: percent(94), ..column(2.0) };
    commands.spawn((
        CaptionRow,
        Node { width: percent(100), justify_content: JustifyContent::Center, ..at(px(0), auto(), auto(), px(CAPTION_HEIGHTS[0])) },
        children![(
            Group::Caption,
            CaptionWords,
            words,
            BackgroundColor(BACKING),
            children![(Line::Speaker, fonts.text("", 18.0, QUIET)), (Line::Caption, fonts.lines("", 34.0, CLEAR, Justify::Center))]
        )],
    ));
}

fn switch(commands: &mut Commands, fonts: &Fonts) {
    let [w, h] = PLATE;
    let plate = Node {
        width: px(w),
        height: px(h),
        border: UiRect::all(px(1.5)),
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    let slot = Node { width: px(18), height: px(68), top: px(20), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(9)), ..default() };
    let lever = Node { width: px(26), height: px(30), border_radius: BorderRadius::all(px(4)), ..at(px(w / 2.0 - 14.5), auto(), px(62), auto()) };
    let guard = Node {
        height: px(GUARD_HEIGHT),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(px(1.5)),
        border_radius: BorderRadius::all(px(4)),
        ..at(px(6), px(6), px(8), auto())
    };
    commands.spawn((
        Group::Switch,
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            ..at(px(0), auto(), auto(), px(52))
        },
        children![
            (
                Press::Switch,
                plate,
                BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.82)),
                BorderColor::all(ink(QUIET)),
                children![
                    (slot, BorderColor::all(ink(FAINT)), BackgroundColor(Color::BLACK)),
                    (Lever, lever, BackgroundColor(ink(CLEAR))),
                    (
                        Guard,
                        guard,
                        BackgroundColor(GUARD.with_alpha(0.86)),
                        BorderColor::all(GUARD.lighter(0.12)),
                        ZIndex(1),
                        children![(Line::Button, fonts.text("ARM", 18.0, CLEAR))]
                    ),
                ],
            ),
            (
                Node { padding: UiRect::axes(px(14), px(4)), border_radius: BorderRadius::all(px(4)), ..default() },
                BackgroundColor(BACKING),
                children![(Line::Prompt, fonts.text("", 26.0, CLEAR))]
            ),
        ],
    ));
}

fn strip(commands: &mut Commands, fonts: &Fonts, images: &mut Assets<Image>) {
    let [w, h] = STRIP.map(|v| (v * STRIP_PIXELS) as u32);
    let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let image = images.add(Image::new_fill(size, TextureDimension::D2, &[0; 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()));
    let panel = Node {
        width: px(STRIP[0] + 36.0),
        padding: UiRect::all(px(18)),
        row_gap: px(6),
        border_radius: BorderRadius::all(px(4)),
        // The cloud leaves to the right in every close view, so this corner hides the least.
        ..at(auto(), px(38), auto(), px(38))
    }
    .stacked();
    let head = Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() };
    let row = Node { justify_content: JustifyContent::SpaceBetween, margin: UiRect::top(px(12)), ..default() };
    let gauge = |i| (Line::Gauge(i), fonts.text("", 18.0, QUIET));
    let picture = Node { width: px(STRIP[0]), height: px(STRIP[1]), ..default() };
    commands.spawn((Group::Strip, panel, BackgroundColor(BACKING))).with_children(|p| {
        p.spawn((head, children![(Line::Pressure, fonts.text("", 24.0, CLEAR)), (Line::Clock, fonts.text("", 30.0, CLEAR))]));
        p.spawn((StripImage(image.clone()), ImageNode::new(image), picture)).with_children(|marks| {
            for i in 0..MARKS {
                marks.spawn((Line::Mark(i), at(px(0), auto(), auto(), px(-10)), fonts.text("", 14.0, QUIET)));
            }
        });
        p.spawn((row, children![gauge(1), gauge(2), gauge(3)]));
        p.spawn(fonts.text("dashed: expected    hatched: its spread    solid: measured", 14.0, 0.5));
    });
}

/// Words under each other.
fn list(align_items: AlignItems, place: Node) -> Node {
    Node { row_gap: px(7), align_items, padding: UiRect::axes(px(18), px(16)), border_radius: BorderRadius::all(px(4)), ..place }.stacked()
}

fn cameras(commands: &mut Commands, fonts: &Fonts) {
    commands.spawn((Group::Choices, list(AlignItems::FlexStart, at(px(38), auto(), auto(), px(38))), BackgroundColor(BACKING))).with_children(|p| {
        for (i, shot) in SHOTS.iter().enumerate() {
            p.spawn((Press::Shot(i), fonts.text(&format!("{}   {}", i + 1, shot.name), 19.0, QUIET)));
        }
        p.spawn((Node { margin: UiRect::top(px(8)), ..default() }, fonts.text("drag to look, W A S D to walk, wheel to zoom", 15.0, 0.5)));
    });
}

fn choices(commands: &mut Commands, fonts: &Fonts) {
    let choice = |press, text: &str| (press, fonts.text(text, 19.0, QUIET));
    commands.spawn((
        Group::Choices,
        list(AlignItems::FlexEnd, at(auto(), px(38), px(88), auto())),
        BackgroundColor(BACKING),
        children![
            choice(Press::Take, "Play the take   T"),
            choice(Press::TakeAtC, "Play it from 1000 m"),
            choice(Press::Benchmark, "Run benchmark"),
            (Press::Quality, Line::Quality, fonts.text("", 19.0, QUIET)),
            (Press::Height, Line::Height, fonts.text("", 19.0, QUIET)),
            (Press::Sound, Line::Sound, fonts.text("", 19.0, QUIET)),
            (Press::Range, Line::Range, fonts.text("", 19.0, QUIET)),
            (Press::ReducedMotion, Line::ReducedMotion, fonts.text("", 19.0, QUIET)),
            (Press::ReducedFlash, Line::ReducedFlash, fonts.text("", 19.0, QUIET)),
            choice(Press::FullScreen, "Full screen   F"),
            choice(Press::Hide, "Clean picture   H"),
        ],
    ));
}
