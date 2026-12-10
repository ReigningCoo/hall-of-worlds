//! The wall and floor the level is drawn with now, and any chosen in their
//! place by `client.dress` (debug API) to look at a texture in the game.

#[cfg(feature = "debug-api")]
mod debug_api;

use bevy::prelude::*;

use super::textures::Texture;
use super::theme::{Dressing, rocks};

/// Keeps `Dressed`, and `client.dress` with the debug API.
pub(super) struct DressedPlugin;

impl Plugin for DressedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dressed>();
        #[cfg(feature = "debug-api")]
        debug_api::add(app);
    }
}

/// The level's wall and floor as drawn, and textures chosen in their place
/// (by name, from the underground rocks; others repeat every cell).
#[derive(Resource, Default)]
pub(super) struct Dressed {
    pub(super) now: Option<Dressing>,
    pub(super) wall: Option<String>,
    pub(super) floor: Option<String>,
}

impl Dressed {
    /// `dressing` with any chosen wall and floor in its place.
    pub(super) fn chosen(&self, dressing: Dressing) -> Dressing {
        let named = |name: &Option<String>, or: Texture| match name {
            Some(name) => rocks().named(name).unwrap_or(Texture {
                name: name.clone().leak(),
                cells: 1.0,
            }),
            None => or,
        };
        Dressing {
            wall: named(&self.wall, dressing.wall),
            floor: named(&self.floor, dressing.floor),
        }
    }
}
