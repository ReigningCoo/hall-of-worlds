//! Surfaces lit by radiance cascades (`radiance`): while `RadianceLight`
//! holds its light, the surfaces in sight keep only their tint in their
//! vertices (`tint`) and take all their light from radiance, the sky's
//! included (`sky`, plan PR 5): floors, ground and roads by the light where
//! they are, walls, doors, frames and furniture's sides by the light coming
//! towards them (radiance cascades plan PR 3). Roofs, liquids and holes keep
//! the cell light; memory stays sepia by it, and the Hall of Worlds, lit
//! evenly, never changes.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::dungeon::Level;
use shared::protocol::LevelKind;

use super::SurfaceMaterials;
pub use super::fixed_lights::{FixedGlows, GlowingCells, MovingGlows};
use super::mesh::{Built, LightGrid, Surface};
pub use super::sight_lines::{MaskArea, MaskPlaced};
use super::sight_lines::{SurfaceMaterial, Takes};
use crate::common::{CurrentDungeon, DrawOrigin, RadianceLight, RadianceLit};

mod colours;
mod grid;
mod models;
mod sky;
mod tint;

pub use colours::SurfaceColours;
pub use grid::{Grid, GridAsk, ProbeGrid};
pub use sky::Daylight;

/// The surfaces radiance lights, and which of their faces.
const LIT: [(Surface, Takes); 23] = [
    (Surface::Floor, Takes::All),
    (Surface::Ground, Takes::All),
    (Surface::WallBlend, Takes::All),
    (Surface::Furniture, Takes::All),
    (Surface::Town, Takes::All),
    (Surface::Built(Built::DirtTrack), Takes::All),
    (Surface::Built(Built::GravelTrack), Takes::All),
    (Surface::Built(Built::Boards), Takes::All),
    (Surface::Built(Built::Cobblestone), Takes::All),
    (Surface::Built(Built::Flagstones), Takes::All),
    (Surface::Built(Built::DressedStone), Takes::All),
    (Surface::Wall, Takes::Upright),
    (Surface::Door, Takes::Upright),
    (Surface::Timber, Takes::Upright),
    (Surface::Built(Built::Wattle), Takes::Upright),
    (Surface::Built(Built::Timber), Takes::Upright),
    (Surface::Built(Built::Plaster), Takes::Upright),
    (Surface::Built(Built::Brick), Takes::Upright),
    (Surface::Built(Built::Stone), Takes::Upright),
    (Surface::Built(Built::Palisade), Takes::Upright),
    (Surface::Built(Built::PlankWall), Takes::Upright),
    (Surface::Built(Built::RoughStone), Takes::Upright),
    (Surface::Built(Built::StoneBlocks), Takes::Upright),
];

pub(crate) struct Floors;

impl Plugin for Floors {
    fn build(&self, app: &mut App) {
        app.init_resource::<MaskArea>()
            .init_resource::<FixedGlows>()
            .init_resource::<MovingGlows>()
            .init_resource::<GlowingCells>()
            .init_resource::<Daylight>()
            .init_resource::<RadianceLight>()
            .init_resource::<models::ModelPlace>()
            .init_resource::<GridAsk>()
            .init_resource::<ProbeGrid>()
            .init_resource::<SurfaceColours>()
            .add_systems(
                Update,
                (
                    sky::follow_daylight.before(MaskPlaced),
                    grid::place_grid
                        .in_set(MaskPlaced)
                        .after(super::sight_lines::place_mask),
                    follow_radiance.after(MaskPlaced),
                    models::follow_models.after(MaskPlaced),
                    colours::follow_colours.before(MaskPlaced),
                ),
            );
    }
}

/// What building the level's meshes needs of radiance: whether it is on.
#[derive(SystemParam)]
pub(super) struct RadianceDrawing<'w> {
    light: Res<'w, RadianceLight>,
}

impl RadianceDrawing<'_> {
    /// Whether radiance lights the surfaces now.
    pub(super) fn on(&self) -> bool {
        self.light.0.is_some()
    }

    /// Whether it was switched or retuned.
    pub(super) fn is_changed(&self) -> bool {
        self.light.is_changed()
    }

    /// The lit faces keep only their tint: radiance brings their light.
    pub(super) fn leave_tint(
        &self,
        solid: &mut [Mesh],
        place: (&Level, DrawOrigin),
        all: &LightGrid,
    ) {
        tint::leave_tint(solid, place, all);
    }
}

/// Radiance's light while it lights this level: never in the Hall of
/// Worlds, lit evenly.
fn wanted(light: &RadianceLight, dungeon: &CurrentDungeon) -> Option<RadianceLit> {
    let in_hall = matches!(
        dungeon.info.as_ref().map(|info| &info.kind),
        Some(LevelKind::Hall { .. })
    );
    light.0.clone().filter(|_| !in_hall)
}

/// Gives the lit surfaces' materials radiance's light and the sky's, or
/// takes them away.
#[allow(clippy::type_complexity)]
fn follow_radiance(
    (light, daylight, grid): (Res<RadianceLight>, Res<Daylight>, Res<ProbeGrid>),
    dungeon: Res<CurrentDungeon>,
    surfaces: Option<Res<SurfaceMaterials>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut given: Local<(Option<RadianceLit>, Vec3, ProbeGrid)>,
) {
    let Some(surfaces) = surfaces else {
        return;
    };
    let wanted = (wanted(&light, &dungeon), daylight.sky, *grid);
    if *given == wanted {
        return;
    }
    for (surface, takes) in LIT {
        if let Some(mut material) = materials.get_mut(&surfaces.solid[surface.index()]) {
            material.extension.set_light(wanted.0.as_ref(), takes);
            material.extension.set_sky(wanted.1);
            if let Some(placed) = wanted.2.0 {
                material.extension.place_radiance(placed.min, placed.size());
            }
        }
    }
    *given = wanted;
}
