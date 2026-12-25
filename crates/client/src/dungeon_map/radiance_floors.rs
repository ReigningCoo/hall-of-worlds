//! Surfaces lit by radiance cascades (`radiance`), the only light in sites
//! (radiance cascades plan PR 7): the vertices hold only each surface's tint
//! and shading, and every surface takes its light from radiance, the sky's
//! included (`sky`, plan PR 5): floors, ground, roads and liquids by the
//! light where they are, walls, doors, frames and furniture's sides by the
//! light coming towards them (PR 3), wall tops by the brightest light beside
//! them, roofs and mill sails by the sky's. Memory stays sepia, and the Hall
//! of Worlds, lit evenly, never takes it.

use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::SurfaceMaterials;
pub use super::fixed_lights::{FixedGlows, GlowingCells, MovingGlows};
use super::mesh::Surface;
pub use super::sight_lines::{MaskArea, MaskPlaced};
use super::sight_lines::{SurfaceMaterial, Takes};
use super::sun_shadows::SunShade;
use crate::common::{CurrentDungeon, GameView, RadianceLight, RadianceLit};

mod blockers;
mod colours;
mod grid;
mod models;
mod passers;
mod sky;

pub use blockers::{Blocker, LampBlockers};
pub use colours::SurfaceColours;
pub use grid::{Grid, GridAsk, ProbeGrid};
pub(super) use models::ModelPlace;
pub use passers::{LampPassers, Passer, PassersPlaced};
pub use sky::Daylight;

/// How each surface takes radiance's light.
fn takes(surface: Surface) -> Takes {
    match surface {
        Surface::Wall | Surface::Door | Surface::Timber => Takes::Upright,
        Surface::TownBlend => Takes::Sky,
        Surface::Built(built) if built.is_roof() => Takes::Sky,
        Surface::Built(built) if built.is_wall() => Takes::Upright,
        _ => Takes::All,
    }
}

pub(crate) struct Floors;

impl Plugin for Floors {
    fn build(&self, app: &mut App) {
        app.init_resource::<MaskArea>()
            .init_resource::<FixedGlows>()
            .init_resource::<MovingGlows>()
            .init_resource::<GlowingCells>()
            .init_resource::<Daylight>()
            .init_resource::<RadianceLight>()
            .init_resource::<crate::common::ModelsLitBy>()
            .init_resource::<models::ModelPlace>()
            .init_resource::<GridAsk>()
            .init_resource::<ProbeGrid>()
            .init_resource::<SurfaceColours>()
            .init_resource::<blockers::LampBlockers>()
            .init_resource::<LampPassers>()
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
                    blockers::follow_blockers
                        .after(sky::follow_daylight)
                        .before(MaskPlaced),
                    passers::follow_passers
                        .in_set(PassersPlaced)
                        .after(super::showing::hide_unseen_tokens)
                        .run_if(in_state(GameView::Dungeon)),
                ),
            );
    }
}

/// Radiance's light while it lights this level: never in the Hall of
/// Worlds, lit evenly.
pub(super) fn wanted(light: &RadianceLight, dungeon: &CurrentDungeon) -> Option<RadianceLit> {
    let in_hall = matches!(
        dungeon.info.as_ref().map(|info| &info.kind),
        Some(LevelKind::Hall { .. })
    );
    light.0.clone().filter(|_| !in_hall)
}

/// Gives the lit surfaces' materials radiance's light, the sky's and what the
/// sun's shadows take from it, or takes them away.
#[allow(clippy::type_complexity)]
fn follow_radiance(
    (light, daylight, grid): (Res<RadianceLight>, Res<Daylight>, Res<ProbeGrid>),
    shade: Res<SunShade>,
    dungeon: Res<CurrentDungeon>,
    surfaces: Option<Res<SurfaceMaterials>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut given: Local<(Option<RadianceLit>, Vec3, ProbeGrid, Vec3)>,
) {
    let Some(surfaces) = surfaces else {
        return;
    };
    let wanted = (wanted(&light, &dungeon), daylight.sky, *grid, shade.0);
    if *given == wanted {
        return;
    }
    for surface in Surface::ALL {
        if let Some(mut material) = materials.get_mut(&surfaces.solid[surface.index()]) {
            material
                .extension
                .set_light(wanted.0.as_ref(), takes(surface));
            material.extension.set_sky(wanted.1);
            material.extension.set_sun_shade(wanted.3);
            if let Some(placed) = wanted.2.0 {
                material.extension.place_radiance(placed.min, placed.size());
            }
        }
    }
    *given = wanted;
}
