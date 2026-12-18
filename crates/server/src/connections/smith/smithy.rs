//! Where a smith is working (smithing plan PR 3), checked before each run:
//! the Forge asked for (`SmithingOrder::bench`), which they must face, with
//! its tools and its fire (lit by Make Campfire and fed with kindling, as a
//! hearth, or always lit in castles and forts); else a town's virtual Forge,
//! always lit; else only what they carry, with no forge's heat.

use shared::crafting_bench::{Craft, town_forge};
use shared::item::Item;
use shared::smithing::{ForgeHeat, SmithingOrder, Smithy};

use crate::ServerWorld;
use crate::connections::stand::Stand;
use crate::sites::campfires::fire_now;
use crate::sites::{BenchKey, bench_tools};

/// The smithy found for an order, owning what `Smithy` borrows.
pub(crate) struct SmithyHere {
    /// The Forge's tools, if at one.
    pub(super) bench: Option<Vec<Item>>,
    pub(super) town: bool,
    pub(super) heat: ForgeHeat,
    /// The Forge faced, whose tools wear first.
    pub(super) faced: Option<(BenchKey, Craft)>,
}

impl SmithyHere {
    /// As the rules take it.
    pub(super) fn smithy(&self) -> Smithy<'_> {
        Smithy {
            bench: self.bench.as_deref(),
            town: self.town,
            heat: self.heat,
        }
    }
}

/// The smithy someone at `stand` is at for `order` (a player, or a
/// hireling: companions' home plan PR 12a); `Err` if it asks for a Forge
/// they aren't at, facing it.
pub(super) fn smithy_here(
    stand: Stand,
    world: &mut ServerWorld,
    order: &SmithingOrder,
) -> Result<SmithyHere, ()> {
    let mut here = SmithyHere {
        bench: None,
        town: false,
        heat: ForgeHeat::default(),
        faced: stand.faced_bench(order.bench),
    };
    if let Some(asked) = order.bench {
        let bench = stand.asked_bench(Craft::Forge, asked).ok_or(())?;
        let now = fire_now(world);
        let tools = bench_tools(world, bench.key, bench.craft);
        here.heat = ForgeHeat {
            forge: true,
            lit: tools.is_lit(now),
            always_lit: tools.always_lit,
        };
        here.bench = Some(tools.tools().to_vec());
        return Ok(here);
    }
    if stand.site_kind().is_some_and(town_forge) {
        here.town = true;
        // A town's forge is always lit (`crafting_bench::town_forge`).
        here.heat = ForgeHeat {
            forge: true,
            lit: true,
            always_lit: true,
        };
    }
    Ok(here)
}
