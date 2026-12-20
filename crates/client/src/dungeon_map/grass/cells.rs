//! What each cell of a chunk grows from (how full, its ground, the land's
//! look, a tree), and a fingerprint of it all with the plants nearby, so a
//! chunk is built again only when one of those has changed.

use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use shared::dungeon::Cell;

use super::super::outdoor_ground::GroundMap;
use super::CHUNK;
use super::blades::CellGrass;
use super::land::ChunkLand;
use super::place::fill;
use crate::common::CurrentDungeon;

/// The cells of chunk `(cx, cy)` with any grass, in order.
pub(super) fn chunk_cells(
    dungeon: &CurrentDungeon,
    ground: &GroundMap,
    land: ChunkLand,
    (cx, cy): (i64, i64),
) -> Vec<((i64, i64), CellGrass)> {
    let level = &dungeon.level;
    let mut cells = Vec::new();
    for y in cy * CHUNK..(cy + 1) * CHUNK {
        for x in cx * CHUNK..(cx + 1) * CHUNK {
            let kind = ground.kind_at(x, y);
            let fill = fill(level, &dungeon.borders, kind, land.growth, (x, y));
            if let Some(kind) = kind.filter(|_| fill.share > 0.0) {
                let tree = level.cell(x, y) == Cell::Tree;
                cells.push((
                    (x, y),
                    CellGrass {
                        fill,
                        kind,
                        look: land.look,
                        tree,
                    },
                ));
            }
        }
    }
    cells
}

/// A hash of what chunk `chunk`'s `cells` grow from and the `plants` within
/// a cell of it.
pub(super) fn fingerprint(
    cells: &[((i64, i64), CellGrass)],
    plants: &BTreeSet<(i64, i64)>,
    (cx, cy): (i64, i64),
) -> u64 {
    let mut hasher = DefaultHasher::new();
    for (at, grass) in cells {
        at.hash(&mut hasher);
        grass.fill.share.to_bits().hash(&mut hasher);
        grass.fill.tuft.hash(&mut hasher);
        grass.kind.hash(&mut hasher);
        grass.tree.hash(&mut hasher);
        grass.look.height.to_bits().hash(&mut hasher);
    }
    let low = (cx * CHUNK - 1, cy * CHUNK - 1);
    let high = ((cx + 1) * CHUNK, (cy + 1) * CHUNK);
    for &(x, y) in plants.range(low..=(high.0, high.1)) {
        if (low.1..=high.1).contains(&y) {
            (x, y).hash(&mut hasher);
        }
    }
    hasher.finish()
}
