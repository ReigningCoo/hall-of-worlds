//! Decor (`shared::decor`, tavern furniture plan PR 5) as models: things
//! hanging on walls' faces, chandeliers over their cells, rugs on the floor,
//! and candles standing on tables (`furniture::Candles`), each built once per
//! look from simple coloured solids (`model.rs`) with a black outline.
//! Remembered like bottles on racks: in sepia once seen, in colour too while
//! in sight; flames only while in sight, in their own colours whatever the
//! light. The light they give is `fixed_lights`'.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::decor::Decor;
use shared::furniture::{Furniture, Piece};

use super::daylight::{open_air, under_sky};
use super::furniture::{TABLE_TOP, lift_on};
use super::herbs::HerbMaterials;
use super::sight_lines::SurfaceMaterial;
use super::trees::TreeMaterials;
use super::{CELL_SIZE, DungeonScene, Shown, cell_centre};
use crate::common::{CasterMaterial, CurrentDungeon, DrawOrigin, DrawnGround, GroundShade};

// Split into files (`cargo xtask lint` keeps files small).
mod boards;
mod candles;
mod clutter;
mod colours;
mod games;
mod inn_room;
mod look;
mod model;
mod pegs;
mod rugs;
mod trophies;

pub(super) use inn_room::{CHEST_HEIGHT, WARDROBE_HEIGHT};
use look::{DecorLook, placed};
pub(super) use look::{WALL_FACE, turn_to};
pub(super) use model::{DecorMeshes, Model, srgb};

/// Decor's models built so far, by look.
#[derive(Resource, Default)]
pub(super) struct DecorModels(HashMap<DecorLook, DecorMeshes>);

/// One piece as drawn, to tell when it must be drawn again.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    /// The drawing origin it was placed from.
    origin: DrawOrigin,
    lit: bool,
    look: DecorLook,
    /// Where it is, in tenths of a unit.
    at: IVec3,
    /// How it is turned, in hundredths: the next floor may have the same
    /// piece at the same place facing another way.
    turn: IVec4,
}

/// What a drawn piece is known by: decor by its place, candles by their
/// cell, a board, barrel or sacks by the cell of the furniture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    Decor(shared::decor::DecorSlot),
    Candles((i64, i64)),
    Furniture((i64, i64)),
}

/// The decor drawn now.
#[derive(Resource, Default)]
pub(super) struct DrawnDecor {
    drawn: HashMap<Key, (Entity, Drawn)>,
    /// What was seen last time.
    looks: Option<u64>,
}

/// One piece to draw: its key, look, the cells it is seen with and where it
/// stands.
struct Wanted {
    key: Key,
    look: DecorLook,
    cells: Vec<(i64, i64)>,
    place: Transform,
}

/// Draws decor and candles again when what is seen, the level or the ground
/// change.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_decor(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    (dungeon, shown, heights): (Res<CurrentDungeon>, Res<Shown>, Res<DrawnGround>),
    (lit, sepia, caster): (Res<HerbMaterials>, Res<TreeMaterials>, Res<CasterMaterial>),
    mut models: ResMut<DecorModels>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: ResMut<DrawnDecor>,
) {
    let unchanged = !dungeon.is_changed() && !heights.is_changed();
    if drawn.looks == Some(shown.looks) && unchanged {
        return;
    }
    drawn.looks = Some(shown.looks);
    let level = &dungeon.level;
    // The highest ground under some cells, in world units.
    let ground = |cells: &[(i64, i64)]| {
        (cells.iter())
            .map(|&(x, y)| heights.height_of(x, y) * CELL_SIZE)
            .fold(f32::MIN, f32::max)
    };
    let mut wanted: Vec<Wanted> = (level.decor())
        .map(|decor| {
            let cells = seen_with(decor);
            Wanted {
                key: Key::Decor(decor.slot()),
                look: DecorLook::of(decor),
                place: placed(decor, heights.origin, ground(&cells)),
                cells,
            }
        })
        .collect();
    for piece in level.furniture_on_top() {
        let Furniture::Candles { candles } = piece.furniture else {
            continue;
        };
        let under = level.furniture_at(piece.at.0, piece.at.1);
        let table: Vec<(i64, i64)> = under.map_or(vec![piece.at], |table| table.cells().collect());
        let top = ground(&table) + TABLE_TOP + under.map_or(0.0, lift_on);
        wanted.push(Wanted {
            key: Key::Candles(piece.at),
            look: DecorLook::Candles(candles),
            cells: vec![piece.at],
            place: candles_place(piece, heights.origin, top),
        });
    }
    wanted.extend(level.furniture().filter_map(|piece| {
        let (look, lift) = furniture_look(piece)?;
        let cells: Vec<(i64, i64)> = piece.cells().collect();
        Some(Wanted {
            key: Key::Furniture(piece.at),
            look,
            place: furniture_place(piece, heights.origin, ground(&cells) + lift),
            cells,
        })
    }));
    let mut keep = HashMap::new();
    for want in wanted {
        if !want
            .cells
            .iter()
            .any(|&(x, y)| dungeon.remembered.is_seen(x, y))
        {
            continue;
        }
        let in_sight = (shown.sight.as_ref())
            .is_some_and(|sight| want.cells.iter().any(|&(x, y)| sight.is_seen(x, y)));
        let now = Drawn {
            origin: heights.origin,
            lit: in_sight,
            look: want.look,
            at: (want.place.translation * 10.0).round().as_ivec3(),
            turn: turn_of(want.place.rotation),
        };
        if let Some((entity, was)) = drawn.drawn.remove(&want.key) {
            if was == now {
                keep.insert(want.key, (entity, was));
                continue;
            }
            commands.entity(entity).despawn();
        }
        let model = (models.0)
            .entry(want.look)
            .or_insert_with(|| want.look.build().build(&mut meshes, want.look.thin()))
            .clone();
        let mut spawned = commands.spawn((want.place, Visibility::default()));
        if now.lit
            && let Some(shade) = shade_of(&want, &model)
        {
            spawned.insert(shade);
        }
        spawned.with_children(|piece| {
            let mut copy = |mesh: &Handle<Mesh>, material: &Handle<SurfaceMaterial>| {
                piece.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    NotShadowCaster,
                ));
            };
            copy(&model.memory, &sepia.memory);
            copy(&model.outline, &sepia.outline);
            if now.lit {
                copy(&model.fill, &lit.fill);
                copy(&model.outline, &lit.outline);
                if let Some(flames) = &model.flames {
                    copy(flames, &lit.glow);
                }
            }
            if casts(&want, &dungeon) {
                piece.spawn(caster.casting(&model.fill));
            }
        });
        let entity = spawned.id();
        commands.entity(*scene).add_child(entity);
        keep.insert(want.key, (entity, now));
    }
    for (_, (entity, _)) in drawn.drawn.drain() {
        commands.entity(entity).despawn();
    }
    drawn.drawn = keep;
}

/// The cells `decor` is seen with, which have the ground it stands over: for
/// something on a wall only the one in front. The wall's own is seen from its
/// other side too, where it doesn't hang.
fn seen_with(decor: &Decor) -> Vec<(i64, i64)> {
    match *decor {
        Decor::Wall { wall, face, .. } => vec![face.beside(wall)],
        _ => decor.cells(),
    }
}

/// How something drawn is turned, in hundredths, to tell when it changes.
pub(super) fn turn_of(rotation: Quat) -> IVec4 {
    (Vec4::from(rotation) * 100.0).round().as_ivec4()
}

/// What furniture drawn with decor looks like (a games table's board, a
/// barrel, sacks, a bed, chest or wardrobe), and how high over the ground it
/// stands; `None` for the rest.
fn furniture_look(piece: &Piece) -> Option<(DecorLook, f32)> {
    Some(match piece.furniture {
        Furniture::GamesTable { game } => (DecorLook::Board(game), TABLE_TOP),
        Furniture::Barrel { barrel } => (DecorLook::Barrel(barrel, piece.material), 0.0),
        Furniture::Sacks { sacks } => {
            let seed = shared::rng::Seed::new(0).derive("furniture look");
            let variant = seed.at(&[piece.at.0, piece.at.1]) % 9;
            (DecorLook::Sacks(sacks, variant as u8), 0.0)
        }
        Furniture::Bed { bed } => {
            let seed = shared::rng::Seed::new(0).derive("furniture look");
            let variant = seed.at(&[piece.at.0, piece.at.1]) % 5;
            (DecorLook::Bed(bed, piece.material, variant as u8), 0.0)
        }
        Furniture::Chest { chest } => (DecorLook::Chest(chest, piece.material), 0.0),
        Furniture::Wardrobe { wardrobe } => (DecorLook::Wardrobe(wardrobe, piece.material), 0.0),
        _ => return None,
    })
}

/// Whether a piece throws a shadow from the sun: out in the open, and not
/// lying flat.
fn casts(want: &Wanted, dungeon: &CurrentDungeon) -> bool {
    let air = open_air(dungeon);
    !matches!(want.look, DecorLook::Rug(..) | DecorLook::Board(_))
        && (want.cells.iter()).any(|&(x, y)| under_sky(dungeon.level.cell(x, y), air))
}

/// The dark patch under a piece standing on the floor: furniture's, but for
/// a games table's board, which lies on the table.
fn shade_of(want: &Wanted, model: &DecorMeshes) -> Option<GroundShade> {
    match (want.key, want.look) {
        (Key::Furniture(_), DecorLook::Board(_)) => None,
        (Key::Furniture(_), _) => Some(GroundShade::Block(model.fill.clone())),
        _ => None,
    }
}

/// Where a piece of furniture drawn with decor stands, `up` over the middle
/// of its cells, turned the way it faces.
fn furniture_place(piece: &Piece, origin: DrawOrigin, up: f32) -> Transform {
    let (x, y) = piece.at;
    let (width, height) = (f32::from(piece.size.0), f32::from(piece.size.1));
    let middle = origin.cell(x, y) + Vec2::new(width - 1.0, height - 1.0) / 2.0;
    let at = Vec3::new(middle.x * CELL_SIZE, up, middle.y * CELL_SIZE);
    Transform::from_translation(at).with_rotation(turn_to(piece.facing))
}

/// Where candles stand on their table's top at `top`: a pair side by side
/// across the way they face.
fn candles_place(piece: &Piece, origin: DrawOrigin, top: f32) -> Transform {
    let (x, y) = piece.at;
    let at = cell_centre(origin, x, y).with_y(top);
    Transform::from_translation(at).with_rotation(turn_to(piece.facing))
}

#[cfg(test)]
mod tests;
