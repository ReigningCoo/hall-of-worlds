//! Where each wood's grain and each stone are in the furniture atlas
//! (`textures/furniture_atlas.jpg`, made by `cargo xtask textures` in the
//! order `xtask/textures.ron` lists them): grey Poly Haven textures, each
//! with a border of itself wrapped round so smooth sampling stays inside it.

use shared::furniture::{Material, Stone, Wood};

/// Tiles across and down the atlas.
const COLUMNS: f32 = 4.0;
const ROWS: f32 = 3.0;
/// Pixels across a tile, and its border (xtask's `atlas::PAD`: an eighth).
const TILE_PIXELS: f32 = 256.0;
const PAD_PIXELS: f32 = TILE_PIXELS / 8.0;

const STRAIGHT: usize = 0;
const COARSE: usize = 1;
const WAVY: usize = 2;
const KNOTTY: usize = 3;
/// A wooden table's top, worn by use.
const WORN_TOP: usize = 4;
const GRANITE: usize = 5;
const SANDSTONE: usize = 6;
const LIMESTONE: usize = 7;
const MARBLE: usize = 8;
const SLATE: usize = 9;
/// A wood's end, its growth rings.
pub(super) const END_GRAIN: usize = 10;

/// The picture a material's faces show (a wooden table's top its worn one).
pub(super) fn tile(material: Material, top: bool) -> usize {
    match material {
        Material::Wood(_) if top => WORN_TOP,
        Material::Wood(wood) => match wood {
            Wood::Ash | Wood::Beech | Wood::Cherry | Wood::Ebony => STRAIGHT,
            Wood::Oak => COARSE,
            Wood::Walnut | Wood::Elm => WAVY,
            Wood::Pine => KNOTTY,
        },
        Material::Stone(stone) => match stone {
            Stone::Granite => GRANITE,
            Stone::Sandstone => SANDSTONE,
            Stone::Limestone => LIMESTONE,
            Stone::Marble => MARBLE,
            Stone::Slate => SLATE,
        },
    }
}

/// Picture coordinates in a tile, from coordinates in it (0 to 1 across,
/// clamped).
pub(super) fn uv(tile: usize, u: f32, v: f32) -> [f32; 2] {
    let (column, row) = (tile as f32 % COLUMNS, (tile as f32 / COLUMNS).floor());
    let cell = TILE_PIXELS + 2.0 * PAD_PIXELS;
    let inside = |t: f32| (PAD_PIXELS + t.clamp(0.0, 1.0) * TILE_PIXELS) / cell;
    [(column + inside(u)) / COLUMNS, (row + inside(v)) / ROWS]
}
