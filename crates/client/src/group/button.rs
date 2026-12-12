//! The Group button, right of the Chat button at the bottom left (the same
//! size, a group of figures on it): pressed or tapped, it does what G does.
//! Hidden while connecting, as the other corner buttons are.

use bevy::prelude::*;

use super::markup::BUTTON;
use crate::common::GameView;
use crate::dom::{bottom_strip, document};
use crate::widgets::{ButtonTooltip, UiId};

/// Marks the button.
#[derive(Component)]
pub(super) struct GroupButton;

pub(super) fn spawn_button(mut commands: Commands) {
    // Above the maps, as the other corner buttons are.
    let button = (document(&BUTTON), GlobalZIndex(15));
    commands.spawn(button).insert(bottom_strip());
}

/// Marks the button once it is built, with its tip.
pub(super) fn bind_button(new: Query<(Entity, &UiId), Added<UiId>>, mut commands: Commands) {
    for (entity, id) in &new {
        if id.parts() == ("hud", "group") {
            let tip = ButtonTooltip("Group".into());
            commands.entity(entity).insert((GroupButton, tip));
        }
    }
}

/// The button is hidden while connecting.
pub(super) fn show_button(
    view: Res<State<GameView>>,
    button: Option<Single<&mut Visibility, With<GroupButton>>>,
) {
    // (Not there until its markup is built.)
    let Some(mut button) = button else {
        return;
    };
    button.set_if_neq(if *view.get() == GameView::Connecting {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}
