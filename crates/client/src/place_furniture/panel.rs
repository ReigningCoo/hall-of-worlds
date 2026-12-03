//! The Place panel: the piece being put down (or that none is carried), why
//! it can't go where the pointer is (or how to place and take back), and
//! Turn, Next and Done. Done, Esc, closing it, or leaving the map stops
//! placing.

use bevy::prelude::*;
use shared::door::Side;

use super::choose::{candidates, next_after};
use super::markup::PLACE;
use super::{AT, Placing};
use crate::common::{ClickMode, GameView, PlacingGhost};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};
use crate::inventory::{Carried, GroundInReach};

/// What the player is told when the piece fits, or the pointer is elsewhere.
const HOW: &str = "Click where it goes. Click a piece you put down to take it back.";

/// Opens the panel, if not open.
pub(super) fn open_panel(placing: &mut Placing, dom: &mut Dom, commands: &mut Commands) {
    if placing.panel.is_some() {
        dom.raise("place/panel");
        return;
    }
    placing.panel = Some(commands.spawn(document(&PLACE)).insert(top_strip()).id());
    dom.start_at("place/panel", AT);
}

/// Stops placing: the map's clicks back to travel, the panel closed.
pub(super) fn stop(placing: &mut Placing, mode: &mut ClickMode, commands: &mut Commands) {
    if *mode == ClickMode::PlaceOwn {
        *mode = ClickMode::Normal;
    }
    placing.item = None;
    if let Some(panel) = placing.panel.take() {
        commands.entity(panel).try_despawn();
    }
}

/// The side a quarter turn round from `side`.
pub(super) fn clockwise(side: Side) -> Side {
    match side {
        Side::North => Side::East,
        Side::East => Side::South,
        Side::South => Side::West,
        Side::West => Side::North,
    }
}

/// Esc stops placing rather than opening the system menu.
pub(super) fn close_on_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut placing: ResMut<Placing>,
    mut mode: ResMut<ClickMode>,
    mut commands: Commands,
) {
    if *mode == ClickMode::PlaceOwn && keys.clear_just_pressed(KeyCode::Escape) {
        stop(&mut placing, &mut mode, &mut commands);
    }
}

/// Turn, Next, Done and the close button.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    mut placing: ResMut<Placing>,
    mut mode: ResMut<ClickMode>,
    (carried, ground): (Res<Carried>, Res<GroundInReach>),
    mut commands: Commands,
) {
    for event in events.read() {
        match (event.id.parts(), &event.value) {
            (("place", "turn"), UiValue::Pressed) => {
                placing.facing = clockwise(placing.facing);
            }
            (("place", "next"), UiValue::Pressed) => {
                placing.item = next_after(&candidates(&carried, &ground), placing.item);
            }
            (("place", "done"), UiValue::Pressed) | (("place", "panel"), UiValue::Closed) => {
                stop(&mut placing, &mut mode, &mut commands);
            }
            _ => {}
        }
    }
}

/// The piece's name and what the player is told, as they change.
pub(super) fn show_panel(
    placing: Res<Placing>,
    ghost: Res<PlacingGhost>,
    (carried, ground): (Res<Carried>, Res<GroundInReach>),
    mut dom: Dom,
    mut shown: Local<(String, String)>,
) {
    if placing.panel.is_none() {
        *shown = Default::default();
        return;
    }
    let candidates = candidates(&carried, &ground);
    let item = (placing.item).and_then(|id| candidates.iter().find(|item| item.id == id));
    let (name, words) = match item {
        Some(item) => {
            let words = match ghost.fits {
                Some(Err(why)) => why.words(),
                _ => HOW,
            };
            (item.name(), words)
        }
        None => (
            "No furniture".to_owned(),
            "You have no furniture with you to put down.",
        ),
    };
    if shown.0 != name {
        dom.set_text("place/item", &name);
        shown.0 = name;
    }
    if shown.1 != words {
        dom.set_text("place/words", words);
        shown.1 = words.to_owned();
    }
}

/// Leaving the map, or another click mode taking over, stops placing.
pub(super) fn stop_off_map(
    view: Res<State<GameView>>,
    mut placing: ResMut<Placing>,
    mut mode: ResMut<ClickMode>,
    mut commands: Commands,
) {
    let off = *view.get() != GameView::Dungeon || *mode != ClickMode::PlaceOwn;
    if off && placing.panel.is_some() {
        stop(&mut placing, &mut mode, &mut commands);
    }
}
