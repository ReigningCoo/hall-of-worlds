//! Each kind of place's textures to pick from (the plan's table, owner
//! 2026-12-09), with how many cells one repeat covers: about their real size
//! (Poly Haven gives it) at 1.9 m a cell, never under one cell.

use super::{Shape, Theme};
use crate::dungeon_map::textures::Texture;

const fn t(name: &'static str, cells: f32) -> Texture {
    Texture { name, cells }
}

/// Door leaves, on their own picture coordinates (they swing).
pub(super) const DOOR: Texture = t("rough_pine_door", 1.0);
/// Door and window frames, stair rails, ladders and their pegs.
pub(super) const TIMBER: Texture = t("weathered_planks", 1.1);
/// Furniture's woods and stones, one atlas (`furniture::atlas`), drawn by
/// the mesh's own coordinates.
pub(super) const FURNITURE: Texture = t("furniture_atlas", 1.0);

pub(super) const STONE: Theme = Theme {
    walls: &[
        t("castle_brick_01", 1.0),
        t("castle_brick_07", 1.3),
        t("castle_wall_varriation", 1.1),
        t("medieval_blocks_02", 1.0),
        t("defense_wall", 3.0),
    ],
    floors: &[
        t("monastery_stone_floor", 1.0),
        t("stone_floor", 1.0),
        t("rock_tile_floor", 1.0),
        t("stone_tiles_02", 1.1),
    ],
    shape: Shape::Built,
};

pub(super) const DESERT: Theme = Theme {
    walls: &[
        t("clay_plaster", 1.1),
        t("patterned_clay_wall", 1.0),
        t("large_sandstone_blocks", 1.6),
        t("sandstone_blocks_08", 1.6),
    ],
    floors: &[
        t("clay_floor_001", 1.1),
        t("red_sandstone_tiles", 1.1),
        t("sandstone_cracks", 1.1),
    ],
    shape: Shape::Built,
};

pub(super) const WOOD: Theme = Theme {
    walls: &[
        t("medieval_wood", 1.1),
        t("wood_plank_wall", 1.0),
        t("raw_plank_wall", 1.0),
        t("wood_trunk_wall", 1.0),
    ],
    floors: &[
        t("old_wood_floor", 1.6),
        t("wooden_floor_02", 1.0),
        t("raw_wooden_floor_01", 1.1),
        t("plank_flooring_03", 1.2),
        t("dirt_floor", 1.1),
    ],
    shape: Shape::Built,
};

pub(super) const TENT: Theme = Theme {
    walls: &[t("hessian_380", 1.0)],
    floors: &[t("dirt_floor", 1.1)],
    shape: Shape::Built,
};

/// The Way Inn: plastered stone over worn planks.
pub(super) const INN: Theme = Theme {
    walls: &[
        t("plastered_stone_wall", 1.3),
        t("white_rough_plaster", 1.0),
    ],
    floors: &[t("old_planks_02", 1.1), t("wood_floor_worn", 1.1)],
    shape: Shape::Built,
};

pub(super) const CRYPT: Theme = Theme {
    walls: &[
        t("old_stone_wall", 1.1),
        t("mossy_stone_wall", 1.1),
        t("castle_brick_broken_06", 1.3),
    ],
    floors: &[
        t("rock_tile_floor_02", 1.3),
        t("slab_tiles", 1.2),
        t("mossy_cobblestone", 1.1),
        t("stone_tiles_03", 1.0),
    ],
    shape: Shape::Natural,
};

pub(super) const CAVE: Theme = Theme {
    walls: &[
        t("rock_wall_10", 1.0),
        t("rock_face_03", 1.4),
        t("quarry_wall", 1.0),
    ],
    floors: &[
        t("rock_ground_02", 1.6),
        t("dry_riverbed_rock", 1.1),
        t("brown_mud_rocks_01", 1.0),
        t("gravel_floor", 1.2),
    ],
    shape: Shape::Natural,
};

/// There is no ice texture: rock tinted pale blue (`xtask/textures.ron`).
pub(super) const ICE: Theme = Theme {
    walls: &[t("rock_face_ice", 1.3)],
    floors: &[t("snow_02", 1.1), t("snow_floor", 1.1)],
    shape: Shape::Natural,
};

/// The Hall of Worlds: polished marble, tinted by the Hall's hue
/// (`pictures::floor_tint`), a castle's walls at its edges.
pub(super) const HALL: Theme = Theme {
    walls: STONE.walls,
    floors: &[t("marble_01", 1.0)],
    shape: Shape::Built,
};
