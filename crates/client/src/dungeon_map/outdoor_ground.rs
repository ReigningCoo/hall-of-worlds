//! The outside ground: a Poly Haven texture for each kind (`kinds`: by the
//! land's biome, snow, shore and height, and fields, gardens and the banks of
//! water), chosen cell by cell (`land`, `map`) and blended across cells by the
//! shader from one array of all of them (`layers`).

mod kinds;
mod land;
mod layers;
mod map;

use bevy::prelude::*;

pub use kinds::GroundKind;
pub(super) use layers::GroundLayers;
use layers::make_ground_layers;
pub(super) use map::GroundMap;
pub(super) use map::work_out_ground;

/// The outside ground's resources, and its array made once the textures'
/// mipmaps are.
pub(super) struct OutdoorGroundPlugin;

impl Plugin for OutdoorGroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GroundMap>()
            .init_resource::<GroundLayers>()
            .add_systems(
                Update,
                make_ground_layers.after(super::textures::build_mips),
            );
    }
}
