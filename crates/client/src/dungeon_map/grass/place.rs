//! Where grass grows on a level: how full each cell is (thick on Grass, about
//! half under trees, an odd tuft on plain ground where the land grows much),
//! never on roads, water, borders or bare ground, and the clearings kept round
//! plants and campfires so they are never hidden.

use std::collections::BTreeSet;

use shared::dungeon::{Cell, Level};
use shared::rng::Seed;
use shared::spot::{CELL_SPAN, Spot};
use shared::tree::trunk_spot;

use super::super::outdoor_ground::GroundKind;

/// For which plain ground cells have a tuft.
const TUFTS: Seed = Seed::new(0x6772_6173_7374);

/// How full a cell under a tree is, against a Grass cell's.
const UNDER_TREES: f32 = 0.5;

/// A tuft's share of a full cell, and how likely plain ground is to have one
/// where the land's low growth is full.
pub(super) const TUFT: f32 = 0.3;
const TUFT_CHANCE: f32 = 0.2;

/// No blades within this many cells of a plant's middle, and shorter ones
/// out to `SHORT_TO`.
pub(super) const CLEAR: f32 = 0.55;
pub(super) const SHORT_TO: f32 = 0.85;

/// No blades within this many cells of a tree's trunk.
pub(super) const TRUNK_CLEAR: f32 = 0.2;

/// What a cell holds: how full of grass (0 none, 1 a Grass cell), and whether
/// it is a tuft (blades gathered round one clump).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fill {
    pub share: f32,
    pub tuft: bool,
}

impl Fill {
    pub(super) const NONE: Self = Self {
        share: 0.0,
        tuft: false,
    };
}

/// Whether grass grows on this ground kind: not on sand, snow, rock, cracked
/// earth, nor on fields, gardens and pens.
pub(super) fn grows_on(kind: GroundKind) -> bool {
    !matches!(
        kind,
        GroundKind::RedSand
            | GroundKind::CoastSand
            | GroundKind::Cracked
            | GroundKind::Rock
            | GroundKind::Snow
            | GroundKind::Furrows
            | GroundKind::Garden
            | GroundKind::Dirt
    )
}

/// How full of grass the cell `(x, y)` is, on ground `kind` (`None`: not
/// known yet, so none), where the land's low growth is `growth` (0 to 1).
pub(super) fn fill(
    level: &Level,
    borders: &BTreeSet<(i64, i64)>,
    kind: Option<GroundKind>,
    growth: f32,
    (x, y): (i64, i64),
) -> Fill {
    if borders.contains(&(x, y)) || !kind.is_some_and(grows_on) {
        return Fill::NONE;
    }
    let share = match level.cell(x, y) {
        Cell::Grass => 1.0,
        Cell::Tree => UNDER_TREES,
        Cell::Ground => {
            let roll = (TUFTS.at(&[x, y]) % 10_000) as f32 / 10_000.0;
            if roll < growth.clamp(0.0, 1.0) * TUFT_CHANCE {
                return Fill {
                    share: TUFT,
                    tuft: true,
                };
            }
            0.0
        }
        _ => 0.0,
    };
    Fill { share, tuft: false }
}

/// The cells grass keeps clear of: herb patches, vegetable and fruit plants,
/// fungus patches and campfires.
pub(super) fn plant_cells(level: &Level) -> BTreeSet<(i64, i64)> {
    let mut cells: BTreeSet<(i64, i64)> = level.herbs().map(|(at, _)| at).collect();
    cells.extend(level.vegetable_plants().map(|(at, _)| at));
    cells.extend(level.fruit_plants().map(|(at, _)| at));
    cells.extend(level.fungus_patches().map(|(at, _)| at));
    cells.extend(level.campfires().map(|(at, _)| at));
    cells
}

/// How a blade at `offset` (cells from the middle of cell `(x, y)`) stands
/// against the plants near it: `None` inside a clearing, else how much of its
/// height it keeps (shorter just outside one).
pub(super) fn beside_plants(
    plants: &BTreeSet<(i64, i64)>,
    (x, y): (i64, i64),
    offset: (f32, f32),
) -> Option<f32> {
    let mut nearest = f32::MAX;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if plants.contains(&(x + dx, y + dy)) {
                let (ax, ay) = (offset.0 - dx as f32, offset.1 - dy as f32);
                nearest = nearest.min((ax * ax + ay * ay).sqrt());
            }
        }
    }
    if nearest < CLEAR {
        return None;
    }
    Some(((nearest - CLEAR) / (SHORT_TO - CLEAR)).clamp(0.4, 1.0))
}

/// Whether a blade at `offset` from the middle of a tree cell `(x, y)` stands
/// clear of its trunk.
pub(super) fn clear_of_trunk((x, y): (i64, i64), offset: (f32, f32)) -> bool {
    let Spot { x: tx, y: ty } = trunk_spot(x, y);
    let middle = Spot::middle_of((x, y));
    let span = CELL_SPAN as f32;
    let (dx, dy) = (
        offset.0 - (tx - middle.x) as f32 / span,
        offset.1 - (ty - middle.y) as f32 / span,
    );
    dx * dx + dy * dy >= TRUNK_CLEAR * TRUNK_CLEAR
}
