//! Floors lit by radiance cascades (`radiance`): while `RadianceLight` holds
//! a light texture, the floors and ground in sight keep only the outside's
//! part of the cell light baked into their vertices (`outdoor`), and add the
//! lamps' and fires' light from it. Memory stays sepia by the cell light,
//! walls keep it too (radiance cascades plan PR 3), and the Hall of Worlds,
//! lit evenly, never changes.

use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::SurfaceMaterials;
pub use super::fixed_lights::{FixedGlows, MovingGlows};
use super::mesh::{Built, Surface};
use super::sight_lines::SurfaceMaterial;
pub use super::sight_lines::{MaskArea, MaskPlaced};
use crate::common::{CurrentDungeon, RadianceLight};

mod outdoor;

pub(super) use outdoor::keep_outdoor;

/// The surfaces radiance lights: floors, ground and roads.
const LIT: [Surface; 8] = [
    Surface::Floor,
    Surface::Ground,
    Surface::Built(Built::DirtTrack),
    Surface::Built(Built::GravelTrack),
    Surface::Built(Built::Boards),
    Surface::Built(Built::Cobblestone),
    Surface::Built(Built::Flagstones),
    Surface::Built(Built::DressedStone),
];

pub(crate) struct Floors;

impl Plugin for Floors {
    fn build(&self, app: &mut App) {
        app.init_resource::<MaskArea>()
            .init_resource::<FixedGlows>()
            .init_resource::<MovingGlows>()
            .init_resource::<RadianceLight>()
            .add_systems(Update, follow_radiance);
    }
}

/// Gives the lit surfaces' materials the light texture, or takes it away.
fn follow_radiance(
    light: Res<RadianceLight>,
    dungeon: Res<CurrentDungeon>,
    surfaces: Option<Res<SurfaceMaterials>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut given: Local<Option<Handle<Image>>>,
) {
    let Some(surfaces) = surfaces else {
        return;
    };
    let in_hall = matches!(
        dungeon.info.as_ref().map(|info| &info.kind),
        Some(LevelKind::Hall { .. })
    );
    let wanted = light.0.clone().filter(|_| !in_hall);
    if *given == wanted {
        return;
    }
    for surface in LIT {
        if let Some(mut material) = materials.get_mut(&surfaces.solid[surface.index()]) {
            material.extension.set_light(wanted.clone());
        }
    }
    *given = wanted;
}
