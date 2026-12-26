//! What is drawn over the picture: a guarded switch, one instrument strip, the captions, and a few
//! quiet choices that go away when the pointer rests.

mod build;
mod card;
mod style;
mod update;

use bevy::prelude::*;
use bevy::ui::UiScale;
use bevy::window::PrimaryWindow;

use crate::desk::DeskSystems;

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<style::Fonts>().add_systems(Startup, build::build);
        app.add_systems(
            Update,
            (
                scale,
                update::visibility,
                update::caption_place,
                update::texts,
                update::switch,
                update::strip,
                update::veil,
                update::cameras,
                card::show,
                card::fade,
            )
                .after(DeskSystems),
        );
    }
}

/// The interface is laid out for a window of 1080 lines, at least 1600 points wide so that switch and strip stay
/// apart, and grows and shrinks with it as long as its text can be read.
fn scale(window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let wanted = (window.height() / 1080.0).min(window.width() / 1600.0).max(0.72);
    if scale.0 != wanted {
        scale.0 = wanted;
    }
}
