//! The Astrolabe in The Way Inn's foyer (endgame): a wedge of the gates' own
//! stone with the runes of the gate the player comes out of the inn opposite,
//! golden handprints, and a crystal its planet turns in: golden for a gate that
//! works, smeared for a broken one, black for none. Each player sees their own,
//! and chooses on its panel (`panel`).
//! See `docs/context/client/astrolabe.md`.

mod crystal;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug;
mod hands;
mod look;
mod news;
mod panel;
mod place;
mod planet;
mod ring;
mod runes;
mod shape;
mod stone;
mod wedge;

use bevy::prelude::*;

use crate::common::GameView;
pub use place::ground;
pub use wedge::HEIGHT;

pub struct AstrolabePlugin;

impl Plugin for AstrolabePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            panel::PanelPlugin,
            MaterialPlugin::<stone::AstrolabeStone>::default(),
            MaterialPlugin::<crystal::CrystalMaterial>::default(),
        ))
        .init_resource::<crate::common::Astrolabe>()
        .init_resource::<place::Standing>()
        .init_resource::<planet::Planet>()
        .init_resource::<look::CrystalLook>()
        .add_systems(
            Update,
            (
                news::read_server.in_set(News),
                look::follow,
                place::place,
                (place::show, place::carve_runes, planet::fill, stone::follow),
                crystal::follow,
            )
                .chain()
                .run_if(in_state(GameView::Dungeon)),
        )
        .add_systems(
            Update,
            (news::read_server.in_set(News)).run_if(not(in_state(GameView::Dungeon))),
        )
        .add_systems(OnExit(GameView::Dungeon), place::remove);
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug::add(app);
    }
}

/// Taking in what the server says it is set to, in whichever view.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct News;

#[cfg(test)]
mod tests;
