//! Where a woodworker is working (woodwork plan PR 3), checked before each
//! run: the Workbench asked for (`WoodworkOrder::bench`), which they must
//! face, with its tools and Lathe; else a town's virtual Workbench (its
//! hearth a fire too); else what they carry, at a fire if they face a lit
//! campfire, hearth or fireplace. Logs and parts the order names may lie in
//! reach instead of being carried (logs are heavy). A player's or a
//! hireling's (companions' home plan PR 12a): from where they stand.

use shared::crafting_bench::{Craft, town_workbench};
use shared::id::Id;
use shared::item::Item;
use shared::woodwork::{Product, WoodworkOrder, Work, Workshop, game_day};

use crate::ServerWorld;
use crate::connections::fire_faced::{fire_faced, fire_near};
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;
use crate::sites::{BenchKey, bench_tools};

/// The workshop found for an order, owning what `Workshop` borrows.
pub(crate) struct ShopHere {
    /// The Workbench's tools, if at one.
    pub(super) bench: Option<Vec<Item>>,
    pub(super) town: bool,
    pub(super) fire: bool,
    pub(super) today: u64,
    /// What the order names that lies in reach and isn't carried.
    pub(super) lying: Vec<Item>,
    /// The Workbench faced, whose tools wear first.
    pub(super) faced: Option<(BenchKey, Craft)>,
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

/// The workshop someone at `stand` is at for `order`; `Err` if it asks
/// for a Workbench they aren't at, facing it.
pub(crate) fn workshop_here(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &WoodworkOrder,
) -> Result<ShopHere, ()> {
    let mut here = ShopHere {
        bench: None,
        town: false,
        fire: false,
        today: game_day(world.made_now().minute),
        lying: lying_named(hands, world, order),
        faced: stand.faced_bench(order.bench),
    };
    if let Some(asked) = order.bench {
        let bench = stand.asked_bench(Craft::Workbench, asked).ok_or(())?;
        here.bench = Some(bench_tools(world, bench.key, bench.craft).tools().to_vec());
        // Facing the Workbench, the fire beside it can't be faced too.
        here.fire = fire_near(stand, world);
        return Ok(here);
    }
    if stand.visit.is_none() {
        return Ok(here);
    }
    if stand.site_kind().is_some_and(town_workbench) {
        here.town = true;
        here.fire = true;
        return Ok(here);
    }
    here.fire = fire_faced(stand, world);
    Ok(here)
}

/// The pieces `order` names (its input, its parts) that aren't carried but
/// lie in reach; all lying there for something built of many
/// (`Product::built_of_pieces`).
fn lying_named(hands: &impl Hands, world: &mut ServerWorld, order: &WoodworkOrder) -> Vec<Item> {
    let named: Vec<Id> = match &order.work {
        Work::Process { input, .. } => vec![*input],
        Work::Make { draft, metal, .. }
            if Product::for_making(draft.kind, !metal.is_empty())
                .is_some_and(Product::built_of_pieces) =>
        {
            return hands.all_lying(world);
        }
        Work::Make { parts, .. } => parts.clone(),
    };
    let carried = |id: &Id| hands.inventory().carried_piece(*id).is_some();
    (named.iter().filter(|id| !carried(id)))
        .filter_map(|&id| hands.lying(world, id))
        .collect()
}
