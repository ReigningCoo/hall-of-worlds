//! Where a jeweller is working (jewellery plan PR 3), checked before each
//! run: the Jeweller's Bench asked for (`JewelleryOrder::bench`), which they
//! must face, with its tools and its furnace (lit by Make Campfire and fed
//! with kindling, as a hearth), a campfire by it a flame; a Lapidary Wheel
//! asked for, with its Lap and the abrasives in its storage; a Forge asked
//! for, whose fire heats the Crucible and Blowpipe; else a town's virtual
//! Jeweller's Bench (a town with a Jeweller: every tool, always lit) and
//! Lapidary Wheel (with a Gem Cutter); else what they carry, a lit fire
//! faced a flame for the Blowpipe.

use shared::crafting_bench::{Craft, town_jewellers_bench, town_lapidary_wheel};
use shared::item::Item;
use shared::jewellery::{Heat, JewelleryOrder, Jewelshop};

use crate::ServerWorld;
use crate::connections::fire_faced::{fire_faced, fire_near};
use crate::connections::stand::Stand;
use crate::sites::campfires::fire_now;
use crate::sites::{BenchKey, bench_tools, town_buildings};

/// The workshop found for an order, owning what `Jewelshop` borrows.
pub(crate) struct ShopHere {
    /// The Jeweller's Bench's tools, if at one.
    pub(super) bench: Option<Vec<Item>>,
    /// The Lapidary Wheel faced, where its storage is kept.
    pub(super) wheel: Option<BenchKey>,
    pub(super) storage: Vec<Item>,
    pub(super) town: bool,
    pub(super) lapidary: bool,
    pub(super) heat: Heat,
    /// The bench faced when the order asked for one, whose tools are worn.
    pub(super) faced: Option<(BenchKey, Craft)>,
}

impl ShopHere {
    /// As the rules take it.
    pub(super) fn shop(&self) -> Jewelshop<'_> {
        Jewelshop {
            bench: self.bench.as_deref(),
            town: self.town,
            lapidary: self.lapidary,
            storage: &self.storage,
            heat: self.heat,
        }
    }
}

/// The workshop someone standing at `stand` is at for `order`; `Err` if it
/// asks for a bench they aren't at, facing it.
pub(super) fn jewelshop_here(
    stand: Stand,
    world: &mut ServerWorld,
    order: &JewelleryOrder,
) -> Result<ShopHere, ()> {
    let mut here = ShopHere {
        bench: None,
        wheel: None,
        storage: Vec::new(),
        town: false,
        lapidary: false,
        heat: Heat::default(),
        faced: stand.faced_bench(order.bench),
    };
    let visit = stand.visit;
    if let Some(asked) = order.bench {
        let bench = stand.bench_faced().ok_or(())?;
        if !bench.piece.cells().any(|cell| cell == asked) {
            return Err(());
        }
        let now = fire_now(world);
        let tools = bench_tools(world, bench.key, bench.craft);
        let near = fire_near(stand, world);
        match bench.craft {
            Craft::JewellersBench => {
                let lit = tools.is_lit(now);
                here.heat = Heat {
                    furnace: lit,
                    flame: lit || near,
                };
                here.bench = Some(tools.tools().to_vec());
            }
            Craft::LapidaryWheel => {
                here.lapidary = true;
                here.wheel = Some(bench.key);
                here.storage = tools.storage().to_vec();
                here.heat.flame = near;
            }
            Craft::Forge => {
                let lit = tools.is_lit(now);
                here.heat = Heat {
                    furnace: lit,
                    flame: lit || near,
                };
            }
            _ => return Err(()),
        }
        return Ok(here);
    }
    let town = visit.and_then(|visit| visit.site().map(|site| site.kind()).zip(visit.poi()));
    if let Some((kind, poi)) = town.map(|(kind, poi)| (kind, *poi)) {
        let looks = town_buildings(world, &poi);
        let shops: Vec<_> = looks.iter().map(|look| look.kind).collect();
        here.town = town_jewellers_bench(kind, &shops);
        here.lapidary = town_lapidary_wheel(kind, &shops);
    }
    // A town's Jeweller's Bench is always lit (`crafting_bench::town_jewellers_bench`).
    here.heat = Heat {
        furnace: here.town,
        flame: here.town || fire_faced(stand, world),
    };
    Ok(here)
}
