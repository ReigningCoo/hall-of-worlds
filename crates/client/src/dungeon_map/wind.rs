//! Wind on sites (grass and wind plan PR 3), purely visual: grass sways in
//! gusts crossing the level and parts round creatures standing in it, and
//! in stronger wind trees lean a few degrees, slower. The shaders move them
//! by Bevy's clock (`wind.wesl`); here the materials are told only how hard
//! and which way it blows, and where the creatures are, and only when that
//! changes. Reduce Motion stills the wind; parting stays, as it follows
//! movement.

use bevy::prelude::*;

use super::grass::GrassMaterial;
use super::sight_lines::{MaskPlaced, SurfaceMaterial, Wind};
use super::spawn_scene;
use crate::common::{
    CurrentDungeon, CurrentWorld, GameView, Preferences, ServerClock, Token, WorldReturn,
};
use crate::player::Player;

mod parting;
mod strength;
#[cfg(test)]
mod tests;
mod trees;

pub(super) use trees::SwayingTrees;

/// A wind strength (0 to 1) forced by the debug API over the weather's.
#[derive(Resource, Default)]
pub(super) struct WindForce(pub(super) Option<f32>);

/// The wind the materials were last given, for the debug API.
#[derive(Resource, Default, Clone, Copy)]
pub(super) struct WindNow(pub(super) Wind);

/// Wind on sites.
pub(super) struct WindPlugin;

impl Plugin for WindPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WindForce>()
            .init_resource::<WindNow>()
            .add_systems(Startup, trees::make_swaying_trees.after(spawn_scene))
            .add_systems(
                Update,
                (trees::follow_tint, blow, part.after(MaskPlaced))
                    .run_if(in_state(GameView::Dungeon)),
            );
    }
}

/// Tells grass and swaying trees the wind at the site's place, when it
/// changes.
#[allow(clippy::too_many_arguments)]
fn blow(
    (clock, world, place): (
        Res<ServerClock>,
        Option<Res<CurrentWorld>>,
        Res<WorldReturn>,
    ),
    dungeon: Res<CurrentDungeon>,
    (force, preferences): (Res<WindForce>, Res<Preferences>),
    (grass, trees): (Option<Res<GrassMaterial>>, Option<Res<SwayingTrees>>),
    mut now: ResMut<WindNow>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let sample = world.map(|world| {
        let mut sample = world.weather.sample(place.0.x, place.0.y, clock.hours());
        // Nothing falls at or above the cloud base (the server says).
        if !dungeon.weather.precipitates {
            sample.rain = 0.0;
        }
        sample
    });
    let wind = strength::wind_of(sample, force.0, preferences.graphics.reduce_motion);
    let handles = grass.iter().map(|grass| &grass.0);
    let handles = handles.chain(trees.iter().flat_map(|trees| trees.all()));
    for handle in handles {
        let stale = materials
            .get(handle)
            .is_some_and(|material| !strength::looks_like(material.extension.wind(), wind));
        if stale && let Some(mut material) = materials.get_mut(handle) {
            material.extension.set_wind(wind);
        }
    }
    now.0 = wind;
}

/// Tells grass where the creatures standing in it are, when one moves.
fn part(
    player: Option<Single<&GlobalTransform, With<Player>>>,
    tokens: Query<(&Token, &GlobalTransform, &InheritedVisibility)>,
    grass: Option<Res<GrassMaterial>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let (Some(grass), Some(player)) = (grass, player) else {
        return;
    };
    let standing = (tokens.iter())
        .filter(|(token, _, shown)| !token.no_base && shown.get())
        .map(|(token, placed, _)| parting::Standing {
            at: placed.translation().xz(),
            radius_units: token.base.radius(),
        })
        .collect();
    let wanted = parting::parting(standing, player.translation().xz());
    let stale = materials
        .get(&grass.0)
        .is_some_and(|material| material.extension.parting() != wanted.as_slice());
    if stale && let Some(mut material) = materials.get_mut(&grass.0) {
        material.extension.set_parting(&wanted);
    }
}
