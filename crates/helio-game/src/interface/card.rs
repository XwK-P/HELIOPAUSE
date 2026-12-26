//! The card that says how a benchmark went.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::style::{CLEAR, FAINT, Fonts, QUIET, ink};
use crate::benchmark::{Bench, Outcome, copy};
use crate::desk::Desk;

#[derive(Component)]
pub struct Card;

#[derive(Component, Clone, Copy)]
pub enum Row {
    Verdict,
    Average,
    Low,
    Goals,
    Slowest,
    Saved,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
#[require(RelativeCursorPosition)]
pub enum Act {
    Copy,
    Close,
}

const COPY: &str = "Copy the full result";

pub fn build(commands: &mut Commands, fonts: &Fonts) {
    let row = |row, size, alpha| (row, fonts.lines("", size, alpha, Justify::Left));
    let card = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(12),
        padding: UiRect::all(px(40)),
        max_width: px(980),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(6)),
        ..default()
    };
    let acts = Node { column_gap: px(40), margin: UiRect::top(px(14)), ..default() };
    commands.spawn((
        Card,
        Visibility::Hidden,
        ZIndex(5),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            card,
            BackgroundColor(Color::srgba(0.02, 0.024, 0.03, 0.94)),
            BorderColor::all(ink(FAINT)),
            children![
                fonts.text("Benchmark", 19.0, QUIET),
                row(Row::Verdict, 26.0, CLEAR),
                row(Row::Average, 44.0, CLEAR),
                row(Row::Low, 26.0, CLEAR),
                row(Row::Goals, 21.0, QUIET),
                row(Row::Slowest, 21.0, QUIET),
                row(Row::Saved, 17.0, QUIET),
                (acts, children![(Act::Copy, fonts.text(COPY, 22.0, CLEAR)), (Act::Close, fonts.text("Close", 22.0, CLEAR))]),
            ],
        )],
    ));
}

pub fn show(
    mut desk: ResMut<Desk>,
    mut bench: ResMut<Bench>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut card: Single<&mut Visibility, With<Card>>,
    mut rows: Query<(&Row, &mut Text, &mut Node), Without<Act>>,
    mut acts: Query<(&Act, &RelativeCursorPosition, &mut Text)>,
) {
    let Some(outcome) = &bench.outcome else {
        card.set_if_neq(Visibility::Hidden);
        return;
    };
    // The controls behind the card stay quiet.
    desk.idle = f32::MAX;
    card.set_if_neq(Visibility::Inherited);
    for (row, mut text, mut node) in &mut rows {
        let words = words(*row, outcome);
        if text.0 != words {
            node.display = if words.is_empty() { Display::None } else { Display::Flex };
            text.0 = words;
        }
    }
    let mut close = keys.just_pressed(KeyCode::Escape);
    for (act, at, mut text) in &mut acts {
        if !(buttons.just_pressed(MouseButton::Left) && at.cursor_over()) {
            continue;
        }
        match (act, outcome) {
            (Act::Copy, Outcome::Measured(report, _)) => {
                text.0 = if copy(&report.text()) { "Copied" } else { "Copying failed; use the saved file" }.into();
            }
            (Act::Copy, Outcome::Stopped(why)) => text.0 = if copy(why) { "Copied" } else { "Copying failed" }.into(),
            (Act::Close, _) => close = true,
        }
    }
    if close {
        bench.outcome = None;
        for (_, _, mut text) in acts.iter_mut().filter(|(act, ..)| **act == Act::Copy) {
            text.0 = COPY.into();
        }
    }
}

fn words(row: Row, outcome: &Outcome) -> String {
    let (report, saved) = match (row, outcome) {
        (_, Outcome::Measured(report, saved)) => (report, saved),
        (Row::Verdict, Outcome::Stopped(why)) => return (*why).into(),
        (_, Outcome::Stopped(_)) => return String::new(),
    };
    let card = report.card();
    match row {
        Row::Verdict => card.verdict,
        Row::Average => card.average,
        Row::Low => card.low,
        Row::Goals => card.goals,
        Row::Slowest => card.slowest,
        Row::Saved => match saved.get() {
            None => "Saving".into(),
            Some(Ok(path)) => format!("Saved in {}", path.display()),
            Some(Err(problem)) => problem,
        },
    }
}
