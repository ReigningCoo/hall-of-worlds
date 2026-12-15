//! Place (woodwork plan PR 6, owner 2026-12-01): putting furniture carried
//! as items (or lying in reach) down in the player's own room at The Way
//! Inn, and taking back what they put there. Using the ability turns
//! placing on (`ClickMode::PlaceOwn`) with a small panel (Turn, Next, Done);
//! `dungeon_map` finds the cell under the pointer and draws the ghost
//! (`common::PlacingGhost`), which is worked out here by the server's own
//! rule (`shared::inn::may_place`). A click or tap where it fits puts it
//! down; one on a piece takes it back (the server takes back only what this
//! character put there). See `docs/context/client/place_furniture.md`.

use bevy::prelude::*;
use shared::door::Side;
use shared::id::Id;

use crate::common::{FabSystems, GameView, PointerSystems};
use crate::dom::DomInput;

mod choose;
mod clicks;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod fab;
mod ghost;
mod markup;
mod panel;

/// Turns placing on, or off if it is on (`abilities`, on using Place).
#[derive(Message, Clone, Copy, Debug)]
pub struct TogglePlacing;

/// What is being put down, which way it faces, and the panel while open.
#[derive(Resource)]
pub(super) struct Placing {
    pub(super) item: Option<Id>,
    pub(super) facing: Side,
    pub(super) panel: Option<Entity>,
}

impl Default for Placing {
    fn default() -> Self {
        Self {
            item: None,
            facing: Side::South,
            panel: None,
        }
    }
}

/// Where the panel opens: right of the middle, clear of the player.
const AT: Vec2 = Vec2::new(1240.0, 120.0);

pub struct PlaceFurniturePlugin;

impl Plugin for PlaceFurniturePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Placing>()
            .init_resource::<crate::common::PlacingGhost>()
            .add_message::<TogglePlacing>()
            .add_systems(
                PreUpdate,
                panel::close_on_escape
                    .after(PointerSystems)
                    .before(DomInput::Front),
            )
            .add_systems(
                Update,
                (
                    choose::toggle,
                    panel::answer_panel,
                    choose::keep_item,
                    ghost::make_ghost,
                    clicks::place_or_lift,
                    panel::show_panel,
                )
                    .chain()
                    .run_if(in_state(GameView::Dungeon)),
            )
            .add_systems(Update, panel::stop_off_map)
            .add_systems(
                Update,
                (
                    fab::offer_take_back.in_set(FabSystems::Answer),
                    fab::take_chosen,
                ),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod tests;
