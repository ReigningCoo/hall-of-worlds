//! Where a woodworker is working (woodwork plan PR 3), checked before each
//! run: the Workbench asked for (`WoodworkOrder::bench`), which they must
//! face, with its tools and Lathe; else a town's virtual Workbench (its
//! hearth a fire too); else what they carry, at a fire if they face a lit
//! campfire, hearth or fireplace. Logs and parts the order names may lie in
//! reach instead of being carried (logs are heavy).

use shared::campfire::campfire_faced;
use shared::crafting_bench::{Craft, town_workbench};
use shared::fireplace::fireplace_faced;
use shared::furniture::Furniture;
use shared::id::Id;
use shared::item::Item;
use shared::woodwork::{WoodworkOrder, Work, Workshop, game_day};

use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::campfires::{fire_now, saved_campfire};
use crate::sites::{bench_tools, fireside};

/// The workshop found for an order, owning what `Workshop` borrows.
pub(super) struct ShopHere {
    /// The Workbench's tools, if at one.
    pub(super) bench: Option<Vec<Item>>,
    pub(super) town: bool,
    pub(super) fire: bool,
    pub(super) today: u64,
    /// What the order names that lies in reach and isn't carried.
    pub(super) lying: Vec<Item>,
}

impl ShopHere {
    /// As the rules take it.
    pub(super) fn workshop(&self) -> Workshop<'_> {
        Workshop {
            bench: self.bench.as_deref(),
            town: self.town,
            fire: self.fire,
            today: self.today,
            lying: &self.lying,
        }
    }
}

/// The workshop the player is at for `order`; `Err` if it asks for a
/// Workbench they aren't at, facing it.
pub(super) fn workshop_here(
    client: &Client,
    world: &mut ServerWorld,
    order: &WoodworkOrder,
) -> Result<ShopHere, ()> {
    let mut here = ShopHere {
        bench: None,
        town: false,
        fire: false,
        today: game_day(world.made_now().minute),
        lying: lying_named(client, world, order),
    };
    let visit = client.visit.as_ref();
    if let Some(asked) = order.bench {
        let bench = visit.ok_or(())?.bench_faced(client.heading).ok_or(())?;
        if bench.craft != Craft::Workbench || !bench.piece.cells().any(|cell| cell == asked) {
            return Err(());
        }
        here.bench = Some(bench_tools(world, bench.key, bench.craft).tools().to_vec());
        return Ok(here);
    }
    let Some(visit) = visit else {
        return Ok(here);
    };
    if visit.site().is_some_and(|site| town_workbench(site.kind())) {
        here.town = true;
        here.fire = true;
        return Ok(here);
    }
    here.fire = fire_faced(client, world);
    Ok(here)
}

/// The pieces `order` names (its input, its parts) that aren't carried but
/// lie in the player's reach.
fn lying_named(client: &Client, world: &mut ServerWorld, order: &WoodworkOrder) -> Vec<Item> {
    let named: Vec<Id> = match &order.work {
        Work::Process { input, .. } => vec![*input],
        Work::Make { parts, .. } => parts.clone(),
    };
    let carried = |id: &Id| client.inventory.carried_piece(*id).is_some();
    (named.iter().filter(|id| !carried(id)))
        .filter_map(|&id| crate::ground::lying_stack(client, world, id).ok())
        .collect()
}

/// Whether the player faces a lit fire: a campfire, a hearth or a
/// fireplace.
fn fire_faced(client: &Client, world: &mut ServerWorld) -> bool {
    let Some(visit) = client.visit.as_ref() else {
        return false;
    };
    let now = fire_now(world);
    let level = visit.cells();
    if let Some(piece) = fireplace_faced(level, visit.spot(), client.heading)
        && let Furniture::Fireplace { fireplace } = piece.furniture
        && let Some(held) = visit.held_at(piece.at.0, piece.at.1)
    {
        return fireside(world, held.key, fireplace).is_lit(now);
    }
    if let Some(bench) = visit.bench_faced(client.heading)
        && bench.craft.is_hearth()
    {
        return bench_tools(world, bench.key, bench.craft).is_lit(now);
    }
    let burning = |x: i64, y: i64| level.campfire_at(x, y).is_some();
    let Some((x, y)) = campfire_faced(level, visit.spot(), client.heading, burning) else {
        return false;
    };
    let key = visit.plant_key(x, y);
    saved_campfire(world, key).is_some_and(|fire| fire.is_lit(now))
}
