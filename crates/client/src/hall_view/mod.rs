//! The Hall of Worlds' own looks, over the dungeon view that draws its floor:
//! the World Gates' models, with their codes in runes and water running down
//! their openings, orange for gates the player has gone through, in marble
//! veined with mithril (`stone`), burnt out where they are dark (`looks`).
//! `GateModel`, `GateWater` and `GateStone` are
//! for World Gates on the world map too. See `docs/context/client/hall_view.md`.

mod bend;
mod broken;
mod detail;
mod ease;
mod gate;
mod light;
mod looks;
mod place;
mod raise;
mod scorch;
mod sight;
mod stone;
mod visited;
mod water;
mod worn;

use bevy::prelude::*;

use shared::protocol::LevelKind;

use crate::common::{CurrentDungeon, GameView};
use crate::view3d::View3dSystems;
pub use ease::Ease;
pub use gate::GateModel;
pub use looks::BrokenLooks;
pub use stone::{GateStone, GateStoneMaterial, GateStoneOf, VeinParams, stone_coords};
pub use visited::{GateWater, VisitedGates};

pub struct HallViewPlugin;

impl Plugin for HallViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<water::GateWaterMaterial>::default())
            .add_plugins(MaterialPlugin::<GateStoneMaterial>::default())
            .init_resource::<GateStone>()
            .init_resource::<place::Gates>()
            .init_resource::<worn::Worn>()
            .init_resource::<VisitedGates>()
            .init_resource::<crate::common::BrokenGates>()
            .init_resource::<crate::common::OwnEndgame>()
            .init_resource::<visited::WaterMaterials>()
            .init_resource::<BrokenLooks>()
            .add_systems(
                Update,
                (
                    (visited::read_server, broken::read_server),
                    looks::keep_looks,
                    (visited::colour_water, stone::burn_stone, light::dim_lights),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    place::place_gates,
                    detail::detail_gates,
                    raise::raise_gates,
                    scorch::scorch_ground,
                )
                    .chain()
                    .run_if(in_state(GameView::Dungeon)),
            )
            // In every view, so the water stops when the gates go.
            .add_systems(Update, place::run_water.after(place::place_gates))
            .add_systems(
                Update,
                worn::place_worn
                    .after(bend::set_bend)
                    .run_if(in_state(GameView::Dungeon)),
            )
            .add_systems(Update, bend::set_bend.before(View3dSystems::Place))
            .add_systems(
                OnExit(GameView::Dungeon),
                (
                    place::remove_gates,
                    scorch::remove_scorch,
                    worn::remove_worn,
                ),
            )
            .add_systems(Update, sight::hall_reach.after(View3dSystems::Place))
            .add_systems(Update, stone::follow_motion);
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        {
            use server::debug_api::AddDebugMethod;
            app.add_debug_method("client.gates", broken::gates);
        }
    }
}

/// Whether the player is in the Hall of Worlds, looking at it.
fn in_hall(dungeon: &CurrentDungeon, view: GameView) -> bool {
    view == GameView::Dungeon
        && dungeon
            .info
            .as_ref()
            .is_some_and(|info| matches!(info.kind, LevelKind::Hall { .. }))
}
