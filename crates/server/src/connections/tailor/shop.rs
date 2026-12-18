//! Where a tailor is working (tailoring plan PR 5), checked before each
//! run: the Spinning Wheel, Loom or Tailor's Table asked for
//! (`TailoringOrder::bench`), which they must face, with its tools (and a
//! campfire burning by it heating a Vat); else a town's virtual workshop
//! (all three benches, every tool at Common, its hearth heating a Vat);
//! else what they carry, a Vat heated by a lit fire faced.

use shared::crafting_bench::{Craft, town_tailor};
use shared::item::Item;
use shared::tailoring::{TailoringOrder, Tailorshop};

use crate::ServerWorld;
use crate::connections::fire_faced::{fire_faced, fire_near};
use crate::connections::stand::Stand;
use crate::sites::{BenchKey, bench_tools};

/// The tailoring benches.
const BENCHES: [Craft; 3] = [Craft::SpinningWheel, Craft::Loom, Craft::TailorTable];

/// The workshop found for an order, owning what `Tailorshop` borrows.
pub(crate) struct ShopHere {
    /// The bench's tools and which bench, if at one.
    pub(super) bench: Option<(Vec<Item>, Craft)>,
    pub(super) town: bool,
    pub(super) heat: bool,
    /// The bench faced, whose tools wear first.
    pub(super) faced: Option<(BenchKey, Craft)>,
}

impl ShopHere {
    /// As the rules take it.
    pub(super) fn shop(&self) -> Tailorshop<'_> {
        Tailorshop {
            bench: self.bench.as_ref().map(|(tools, _)| tools.as_slice()),
            craft: self.bench.as_ref().map(|&(_, craft)| craft),
            town: self.town,
            heat: self.heat,
        }
    }
}

/// The workshop someone at `stand` is at for `order` (a player, or a
/// hireling: companions' home plan PR 12a); `Err` if it asks for a bench
/// they aren't at, facing it.
pub(super) fn tailorshop_here(
    stand: Stand,
    world: &mut ServerWorld,
    order: &TailoringOrder,
) -> Result<ShopHere, ()> {
    let mut here = ShopHere {
        bench: None,
        town: false,
        heat: false,
        faced: stand.faced_bench(order.bench),
    };
    if let Some(asked) = order.bench {
        let bench = stand.bench_faced().ok_or(())?;
        if !BENCHES.contains(&bench.craft) || !bench.piece.cells().any(|cell| cell == asked) {
            return Err(());
        }
        let tools = bench_tools(world, bench.key, bench.craft).tools().to_vec();
        here.bench = Some((tools, bench.craft));
        here.heat = fire_near(stand, world);
        return Ok(here);
    }
    if stand.site_kind().is_some_and(town_tailor) {
        here.town = true;
        here.heat = true;
        return Ok(here);
    }
    here.heat = fire_faced(stand, world);
    Ok(here)
}
