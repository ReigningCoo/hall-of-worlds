//! Opening the menu while the connection is lost in play, over the loading
//! screen: Esc or the gear, so the player can log out or go elsewhere rather
//! than wait for a server that may never come back (owner). Connecting goes on
//! behind it, and Continue goes back to the screen.

use bevy::prelude::*;

use super::{GearButton, SystemMenu};
use crate::common::{GameView, LoadingStep, UiPointer};
use crate::dom::Finder;
use crate::minimap::FullMap;
use crate::widgets::{MENU_DEPTH, TextFocus, layer_z};

/// How far in front the gear is in play: above the maps, as the other buttons
/// along the edges are.
const IN_PLAY: GlobalZIndex = GlobalZIndex(15);

/// On the gear's own strip.
#[derive(Component)]
pub(super) struct GearStrip;

/// Where the gear is. Its `ZIndex` puts it in front of the loading screen,
/// which it is as far forward as while that is up (`raise_gear`).
pub(super) fn gear_strip() -> impl Bundle {
    (GearStrip, IN_PLAY, ZIndex(1))
}

/// While the loading screen is up, the gear is in front of it, still behind
/// the menu. (`show_menu` hides it before there is a world.)
pub(super) fn raise_gear(
    step: Res<LoadingStep>,
    mut strip: Single<&mut GlobalZIndex, With<GearStrip>>,
) {
    let z = match *step {
        LoadingStep::Ready => IN_PLAY,
        _ => GlobalZIndex(layer_z(MENU_DEPTH) - 1),
    };
    strip.set_if_neq(z);
}

/// Whether the loading screen is over a game already joined, rather than
/// before the first welcome.
pub(super) fn was_playing(view: Res<State<GameView>>) -> bool {
    *view.get() != GameView::Connecting
}

/// Before the loading screen takes all the input: Esc, or a press on the
/// gear, opens the menu. Nothing else gets either. An open full map, behind the
/// screen, closes as the menu opens, or it would read its presses as its own.
#[allow(clippy::too_many_arguments)]
pub(super) fn open_over_loading(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    pointer: Res<UiPointer>,
    finder: Finder,
    gears: Query<(), With<GearButton>>,
    mut full_map: ResMut<FullMap>,
    mut focus: ResMut<TextFocus>,
    mut menu: ResMut<SystemMenu>,
) {
    let escape = keys.just_pressed(KeyCode::Escape);
    let pressed = mouse.just_pressed(MouseButton::Left);
    if !escape && !pressed {
        return;
    }
    if escape || on_gear(&pointer, &finder, &gears) {
        *menu = SystemMenu::Menu;
        if full_map.open {
            full_map.set_open(false);
        }
        // A text box behind would have the menu's keys.
        focus.0 = None;
    }
    keys.reset_all();
    mouse.reset_all();
}

fn on_gear(pointer: &UiPointer, finder: &Finder, gears: &Query<(), With<GearButton>>) -> bool {
    let on = pointer.0.map(|at| finder.chain_at(at)).unwrap_or_default();
    on.iter().any(|&entity| gears.contains(entity))
}

#[cfg(test)]
mod tests;
