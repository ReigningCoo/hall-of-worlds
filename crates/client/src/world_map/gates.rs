//! A planet's World Gates on the world map, as the server tells them
//! (`CurrentWorld::gates`): tokens with the Hall's gate models (`hall_view`):
//! the frame (marble veined with mithril), the runes of the Hall gate each
//! leads to and the water in its opening, just as that Hall gate looks, on a
//! town's octagonal base, standing well above a tall tower, facing the camera
//! and lit at its apex (`gate_view`). Clicking one travels there and goes through it (`site`).

use std::collections::HashMap;

use bevy::prelude::*;
use shared::hall::GatePlace;
use shared::protocol::GateInfo;
use shared::world::WorldId;

use super::gate_view::spawn_turn;
use super::poi_model::PoiModel;
use super::pois::{MODEL_LIFT, PoiMeshes};
use crate::common::{
    Clickable, CurrentWorld, MapPosition, Portal, SmoothPosition, Token, near_way_round,
};
use crate::hall_view::{GateModel, GateStone, GateStoneOf, GateWater};
use crate::player::Player;
use crate::view3d::TokenView;

/// How tall a gate stands on the world map, in grid points: well above a
/// five-floor tower (11), so it stands out from afar (owner).
const GATE_HEIGHT: f32 = 18.0;

#[cfg(test)]
mod tests;

/// The gate tokens there are, and the world they are of (`None`: none yet).
#[derive(Resource, Default)]
pub(super) struct SpawnedGates {
    entities: Vec<Entity>,
    world: Option<WorldId>,
}

/// The gate tokens, to be placed again as the player goes round the planet.
type PlacedGates<'w, 's> = Query<
    'w,
    's,
    (
        &'static Portal,
        &'static mut MapPosition,
        &'static mut SmoothPosition,
    ),
    (With<GateShape>, Without<Player>),
>;

/// The Hall gate a token's gate leads to, which it looks just like.
#[derive(Component, Clone, Copy)]
pub(super) struct GateShape(GatePlace);

/// How much bigger than the Hall's (in cells) a gate is drawn on the maps.
fn scale_of(place: GatePlace) -> f32 {
    GATE_HEIGHT / GateModel::size(place.design()).1
}

/// Burnt stone, in the maps' pictures (`hall_view` burns the models).
const CHARRED: [u8; 3] = [62, 56, 54];

/// A gate as a poi's model: the Hall gate `place`'s frame and runes, in grid
/// points, the stone burnt where `burnt` says (of a triangle's corners).
pub(super) fn gate_model(place: GatePlace, burnt: impl Fn(&[Vec3; 3]) -> bool) -> PoiModel {
    let (design, scale) = (place.design(), scale_of(place));
    let (frame, runes) = (
        GateModel::frame(design),
        GateModel::runes(design, place.code()),
    );
    let stone = frame.triangles().map(|(corners, colour)| {
        let colour = if burnt(&corners) { CHARRED } else { colour };
        (corners, colour)
    });
    let triangles: Vec<_> = stone
        .chain(runes.triangles())
        .map(|(corners, colour)| (corners.map(|corner| corner * scale), colour))
        .collect();
    PoiModel::from_triangles(triangles)
}

/// Spawns every World Gate of the world (there are only a few, far apart: the
/// world map hides those outside its window), once the view is current, and
/// moves them the near way round the planet from the player as they go.
pub(super) fn spawn_gates(
    mut commands: Commands,
    world: Res<CurrentWorld>,
    player: Single<Ref<MapPosition>, With<Player>>,
    mut spawned: ResMut<SpawnedGates>,
    mut placed: PlacedGates,
) {
    let width = world.surface.width();
    if spawned.world == Some(world.id) {
        if player.is_changed() {
            for (portal, mut at, mut exact) in &mut placed {
                if let Portal::Gate(gate) = portal {
                    let now = beside(gate, player.x, width);
                    at.set_if_neq(now);
                    exact.set_if_neq(SmoothPosition::from(now));
                }
            }
        }
        return;
    }
    spawned.world = Some(world.id);
    for entity in spawned.entities.drain(..) {
        commands.entity(entity).despawn();
    }
    for gate in &world.gates {
        let at = beside(gate, player.x, width);
        spawned.entities.push(spawn_gate(&mut commands, *gate, at));
    }
}

/// Where `gate` stands for a player at `x`, who may have walked on past the
/// seam of a planet `width` round: at its turn nearest them.
fn beside(gate: &GateInfo, x: i64, width: i64) -> MapPosition {
    let across = near_way_round((gate.x - x) as f64, width) as i64;
    MapPosition {
        x: x + across,
        y: gate.y,
    }
}

fn spawn_gate(commands: &mut Commands, gate: GateInfo, at: MapPosition) -> Entity {
    commands
        .spawn((
            Portal::Gate(gate),
            Clickable,
            at,
            SmoothPosition::from(at),
            Token::default(),
            GateShape(GatePlace::from_number(gate.place)),
        ))
        .id()
}

/// Leaving the world map, or moving to another world: the gates go.
pub(super) fn despawn_gates(mut commands: Commands, mut spawned: ResMut<SpawnedGates>) {
    spawned.world = None;
    for entity in spawned.entities.drain(..) {
        commands.entity(entity).despawn();
    }
}

/// A gate's meshes.
#[derive(Clone)]
struct GateMeshSet {
    frame: Handle<Mesh>,
    outline: Handle<Mesh>,
    runes: Handle<Mesh>,
    water: Handle<Mesh>,
}

impl GateMeshSet {
    fn new(place: GatePlace, meshes: &mut Assets<Mesh>) -> Self {
        let (design, scale) = (place.design(), scale_of(place));
        Self {
            frame: meshes.add(GateModel::frame(design).lit_mesh(scale)),
            outline: meshes.add(gate_model(place, |_| false).outline_mesh()),
            runes: meshes.add(GateModel::runes(design, place.code()).lit_mesh(scale)),
            water: meshes.add(GateModel::water(design, scale)),
        }
    }
}

/// The gates' meshes, each made once and forgotten on moving to another world,
/// whose gates lead elsewhere.
#[derive(Resource, Default)]
pub(super) struct GateMeshes {
    models: HashMap<u32, GateMeshSet>,
    /// The runes' own: they never burn with the stone.
    gold: Option<Handle<StandardMaterial>>,
}

/// Gives each new gate token's view its model on an octagonal base, as pois
/// have theirs, the water in its opening and its light, all turning to face
/// the camera (`gate_view`).
pub(super) fn add_gate_models(
    mut commands: Commands,
    mut store: ResMut<PoiMeshes>,
    mut made: ResMut<GateMeshes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    views: Query<(Entity, &TokenView), Added<TokenView>>,
    (shapes, stone): (Query<&GateShape>, Res<GateStone>),
) {
    for (view, token_view) in &views {
        let Ok(&GateShape(place)) = shapes.get(token_view.owner) else {
            continue;
        };
        let set = made
            .models
            .entry(place.number())
            .or_insert_with(|| GateMeshSet::new(place, &mut meshes))
            .clone();
        let gold = made
            .gold
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    perceptual_roughness: 0.9,
                    ..default()
                })
            })
            .clone();
        // Everything turns to face the camera, the light at the top too.
        let apex = MODEL_LIFT + GATE_HEIGHT;
        let turn = spawn_turn(&mut commands, view, apex, place.number());
        let pair = (&mut *meshes, &mut *materials);
        let model = store.attach(
            &mut commands,
            pair,
            turn,
            token_view.owner,
            (set.frame, set.outline),
            true,
        );
        // In marble veined with mithril (`hall_view`), not pois' plain one.
        commands
            .entity(model)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((
                MeshMaterial3d(stone.lit()),
                GateStoneOf {
                    place: place.number(),
                    lit: true,
                },
            ))
            .with_child((Mesh3d(set.runes), MeshMaterial3d(gold)));
        let sheet = commands
            .spawn((
                Mesh3d(set.water),
                // Blue, or orange once gone through (`hall_view`).
                GateWater {
                    place: place.number(),
                    on_planet: true,
                },
                Transform::from_xyz(0.0, MODEL_LIFT, 0.0),
            ))
            .id();
        commands.entity(turn).add_child(sheet);
    }
}
