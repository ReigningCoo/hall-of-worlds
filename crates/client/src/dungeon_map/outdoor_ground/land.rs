//! Which ground each cell of a level is: the land's kind at the world map
//! points round it (the wilderness mixes neighbouring points' kinds cell by
//! cell, so biomes fray into each other), then what the cell itself is
//! (fields, gardens, the banks of water).

use shared::climate::Biome;
use shared::dungeon::{Cell, Level};
use shared::rng::Seed;
use shared::site::FieldLook;
use shared::surface::SurfaceSample;
use shared::wilderness::SCALE;

use super::GroundKind;
use crate::common::{CurrentWorld, MapPosition};
use crate::dungeon_map::field::field_ground;
use crate::surface_style::SurfaceStyle;

/// For choosing which neighbouring point's kind a cell takes.
const MIXING: Seed = Seed::new(0x6772_6f75_6e64_6d78);

/// How much of the way between two points' middles is all the nearer one's:
/// the mixing happens between `EDGE` and `1 − EDGE`.
const EDGE: f32 = 0.2;

/// The land under a level: one kind (a site, standing on one point), or each
/// point's round the wilderness's window.
pub enum Land {
    One(GroundKind),
    Points {
        min_px: i64,
        min_py: i64,
        columns: i64,
        kinds: Vec<GroundKind>,
    },
}

/// The ground of the land at a world map point.
pub fn ground_at(
    world: &CurrentWorld,
    style: &SurfaceStyle,
    water: f64,
    MapPosition { x, y }: MapPosition,
) -> GroundKind {
    // No jitter: it only roughens edges on the map.
    let sample = SurfaceSample {
        jitter: 0.0,
        ..world.surface.sample(x, y)
    };
    let climate = world.climate.sample(x, y, sample.height);
    let kind = style.kind(sample, climate, water);
    let biome = Biome::of(climate.temperature, climate.moisture);
    GroundKind::of_land(kind, biome, climate.moisture, style.mountain_share(sample))
}

impl Land {
    /// Every point round the level's `bounds`, on a planet `planet` points
    /// round (where `x` wraps).
    pub fn round(
        bounds: (i64, i64, i64, i64),
        planet: i64,
        at: impl Fn(MapPosition) -> GroundKind,
    ) -> Self {
        let (min_x, min_y, width, height) = bounds;
        // One more point on the low sides: a cell in a point's first half
        // mixes with the point before.
        let min_px = min_x.div_euclid(SCALE) - 1;
        let min_py = min_y.div_euclid(SCALE) - 1;
        let columns = (min_x + width - 1).div_euclid(SCALE) + 2 - min_px;
        let rows = (min_y + height - 1).div_euclid(SCALE) + 2 - min_py;
        let mut kinds = Vec::with_capacity((columns * rows) as usize);
        for py in min_py..min_py + rows {
            for px in min_px..min_px + columns {
                kinds.push(at(MapPosition {
                    x: px.rem_euclid(planet),
                    y: py,
                }));
            }
        }
        Self::Points {
            min_px,
            min_py,
            columns,
            kinds,
        }
    }

    /// The land's kind at a cell: between points' middles, one of the four
    /// round it, the nearer the likelier, by a hash of the cell.
    pub fn at(&self, x: i64, y: i64) -> GroundKind {
        let (min_px, min_py, columns, kinds) = match self {
            Self::One(kind) => return *kind,
            Self::Points {
                min_px,
                min_py,
                columns,
                kinds,
            } => (min_px, min_py, columns, kinds),
        };
        // Where the cell is among the points' middles: the point at or before
        // it, and how far on towards the next.
        let between = |along: i64| {
            let at = (along as f32 + 0.5) / SCALE as f32 - 0.5;
            let before = at.floor();
            let t = at - before;
            (
                before as i64,
                ((t - EDGE) / (1.0 - 2.0 * EDGE)).clamp(0.0, 1.0),
            )
        };
        let ((px, tx), (py, ty)) = (between(x), between(y));
        let roll = (MIXING.at(&[x, y]) % 10_000) as f32 / 10_000.0;
        let dx = i64::from(roll >= 1.0 - tx);
        // A second roll from the same hash, so the two axes don't line up.
        let roll = (MIXING.at(&[y, x]) % 10_000) as f32 / 10_000.0;
        let dy = i64::from(roll >= 1.0 - ty);
        let index = (py + dy - min_py) * columns + px + dx - min_px;
        kinds
            .get(index as usize)
            .copied()
            .unwrap_or(GroundKind::SparseGrass)
    }
}

/// Every cell's ground's layer, row by row across `level`'s bounds.
pub fn cell_layers(level: &Level, land: &Land, fields: &[FieldLook], ruined: bool) -> Vec<u8> {
    let (min_x, min_y, width, height) = level.bounds();
    let mut layers = Vec::with_capacity((width * height) as usize);
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            layers.push(cell_ground(level, land, fields, ruined, x, y).layer());
        }
    }
    layers
}

/// A cell's own ground: a field's, a garden, the banks of water, or the land's.
fn cell_ground(
    level: &Level,
    land: &Land,
    fields: &[FieldLook],
    ruined: bool,
    x: i64,
    y: i64,
) -> GroundKind {
    let kind = land.at(x, y);
    match level.cell(x, y) {
        Cell::Garden => return GroundKind::Garden,
        Cell::Field => return field_ground(fields, ruined, x, y).unwrap_or(kind),
        _ => {}
    }
    if kind.keeps_banks() {
        return kind;
    }
    let mut next = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)));
    let beside = next.find_map(|(x, y)| match level.cell(x, y) {
        Cell::Shallows => Some(GroundKind::CoastSand),
        Cell::Water | Cell::MurkyWater | Cell::Mud => Some(GroundKind::Mud),
        _ => None,
    });
    beside.unwrap_or(kind)
}

#[cfg(test)]
mod tests;
