//! Whether a crafter is by a lit fire (woodwork's bending, tailoring's
//! Vat): one faced (a campfire, a hearth or a fireplace), or a campfire
//! burning near a bench they work at.

use shared::campfire::campfire_faced;
use shared::fireplace::fireplace_faced;
use shared::furniture::Furniture;

use super::stand::Stand;
use crate::ServerWorld;
use crate::sites::campfires::{fire_now, saved_campfire};
use crate::sites::{bench_tools, fireside};

/// How far from someone, in cells, a campfire heats a bench's work.
const NEAR: i64 = 2;

/// Whether someone faces a lit fire: a campfire, a hearth or a fireplace.
pub(super) fn fire_faced(stand: Stand, world: &mut ServerWorld) -> bool {
    let Some(visit) = stand.visit else {
        return false;
    };
    let now = fire_now(world);
    let level = visit.cells();
    if let Some(piece) = fireplace_faced(level, stand.spot, stand.heading)
        && let Furniture::Fireplace { fireplace } = piece.furniture
        && let Some(held) = visit.held_at(piece.at.0, piece.at.1)
    {
        return fireside(world, held.key, fireplace).is_lit(now);
    }
    if let Some(bench) = stand.bench_faced()
        && bench.craft.is_hearth()
    {
        return bench_tools(world, bench.key, bench.craft).is_lit(now);
    }
    let burning = |x: i64, y: i64| level.campfire_at(x, y).is_some();
    let Some((x, y)) = campfire_faced(level, stand.spot, stand.heading, burning) else {
        return false;
    };
    let key = visit.plant_key(x, y);
    saved_campfire(world, key).is_some_and(|fire| fire.is_lit(now))
}

/// Whether a lit campfire burns within `NEAR` cells of someone (a bench
/// faced keeps them from facing the fire too).
pub(super) fn fire_near(stand: Stand, world: &mut ServerWorld) -> bool {
    let Some(visit) = stand.visit else {
        return false;
    };
    let now = fire_now(world);
    let (px, py) = stand.spot.cell();
    for y in py - NEAR..=py + NEAR {
        for x in px - NEAR..=px + NEAR {
            if visit.cells().campfire_at(x, y).is_none() {
                continue;
            }
            let key = visit.plant_key(x, y);
            if saved_campfire(world, key).is_some_and(|fire| fire.is_lit(now)) {
                return true;
            }
        }
    }
    false
}
