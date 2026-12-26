//! One typeface for reading, one for the title, one ink. Sizes are in pixels of a 1080-line window.

use bevy::prelude::*;
use bevy::text::{Font, FontSize, LetterSpacing, LineHeight};
use bevy::ui::widget::TextShadow;
use helio_ui::{TEXT_FONT, TITLE_FONT};

pub const INK: Color = Color::srgb(0.89, 0.91, 0.94);
/// Behind text, so that it reads against bright steam. Bevy mixes light, not screen values, so this
/// looks like half.
pub const BACKING: Color = Color::srgba(0.0, 0.0, 0.0, 0.78);
pub const GUARD: Color = Color::srgb(0.78, 0.24, 0.16);
/// Weights of the ink: read now, read when needed, and only structure.
pub const CLEAR: f32 = 0.95;
pub const QUIET: f32 = 0.72;
pub const FAINT: f32 = 0.28;

pub fn ink(alpha: f32) -> Color {
    INK.with_alpha(alpha)
}

#[derive(Resource, Clone)]
pub struct Fonts {
    text: Handle<Font>,
    title: Handle<Font>,
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Fonts {
        let mut fonts = world.resource_mut::<Assets<Font>>();
        Fonts { text: fonts.add(Font::from_bytes(TEXT_FONT.to_vec())), title: fonts.add(Font::from_bytes(TITLE_FONT.to_vec())) }
    }
}

impl Fonts {
    pub fn text(&self, text: &str, size: f32, alpha: f32) -> impl Bundle + use<> {
        styled(&self.text, text, size, alpha, 0.0, TextLayout::no_wrap())
    }

    /// Text that goes on in a new line where the window ends.
    pub fn lines(&self, text: &str, size: f32, alpha: f32, justify: Justify) -> impl Bundle + use<> {
        styled(&self.text, text, size, alpha, 0.0, TextLayout::justify(justify))
    }

    pub fn title(&self, text: &str, size: f32, alpha: f32) -> impl Bundle + use<> {
        styled(&self.title, text, size, alpha, 0.42 * size, TextLayout::no_wrap())
    }
}

fn styled(font: &Handle<Font>, text: &str, size: f32, alpha: f32, spacing: f32, layout: TextLayout) -> impl Bundle + use<> {
    (
        Text::new(text),
        TextFont { font: font.into(), font_size: FontSize::Px(size), ..default() },
        TextColor(ink(alpha)),
        LineHeight::RelativeToFont(1.25),
        LetterSpacing::Px(spacing),
        layout,
        TextShadow { offset: Vec2::new(0.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.7 * alpha) },
    )
}
