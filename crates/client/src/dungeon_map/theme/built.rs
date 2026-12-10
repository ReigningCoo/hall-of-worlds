//! The textures of a town's roads, buildings and of walls round sites (owner
//! 2026-12-09), each with how many cells one repeat covers: its real size at
//! about 1.9 m a cell, never under one cell. Ramparts reuse wooden and castle
//! walls.

use crate::dungeon_map::mesh::Built;
use crate::dungeon_map::textures::Texture;

const fn t(name: &'static str, cells: f32) -> Texture {
    Texture { name, cells }
}

/// A made surface's texture.
pub fn built_texture(built: Built) -> Texture {
    match built {
        Built::DirtTrack => t("stony_dirt_path", 1.15),
        Built::GravelTrack => t("gravel_floor_02", 1.05),
        Built::Boards => t("wood_floor_deck", 1.0),
        Built::Cobblestone => t("cobblestone_floor_01", 1.0),
        Built::Flagstones => t("stone_tiles_02", 1.1),
        Built::DressedStone => t("square_cobblestone", 1.05),
        Built::Wattle => t("patterned_clay_plaster", 1.05),
        Built::Timber => t("beam_wall_01", 1.0),
        Built::Plaster => t("white_plaster_rough_01", 1.0),
        Built::Brick => t("medieval_red_brick", 1.05),
        Built::Stone => t("medieval_blocks_02", 1.0),
        Built::MudAndSticks => t("brown_mud_dry", 1.0),
        Built::Thatch => t("thatch_roof_angled", 1.0),
        Built::Shingles => t("roof_planks", 1.0),
        Built::ClayTiles => t("clay_roof_tiles_02", 1.3),
        Built::Slates => t("roof_slates_02", 1.6),
        Built::Palisade => t("wood_trunk_wall", 1.0),
        Built::PlankWall => t("raw_plank_wall", 1.0),
        Built::RoughStone => t("castle_wall_varriation", 1.1),
        Built::StoneBlocks => t("castle_brick_01", 1.0),
    }
}
