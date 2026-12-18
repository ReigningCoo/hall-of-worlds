//! Where a leatherworker is working (leatherwork plan PR 5), checked before
//! each run: the Tannery or Leatherworker's Bench asked for
//! (`LeatherworkOrder::bench`), which they must face; else a town's virtual
//! ones; else (making) only what they carry. A Vat is kept with its bench
//! (`BenchTools::vat`); a town's virtual Vat on the town's first level at
//! `TOWN_VAT`, every character's hides apart.

use shared::crafting_bench::{BenchTools, Craft, town_leather_bench, town_tannery};
use shared::id::Id;
use shared::item::Item;
use shared::leatherwork::{LeatherJob, Leathershop, LeatherworkOrder};
use shared::tanning::has_room;

use crate::ServerWorld;
use crate::connections::stand::Stand;
use crate::sites::{BenchKey, bench_tools};

/// Where a town's virtual Vat is kept, as a bench's cell on its first
/// level: no level has a cell there.
pub(crate) const TOWN_VAT: (i64, i64) = (i64::MIN, i64::MIN);

/// The workshop found for an order, owning what `Leathershop` borrows.
pub(crate) struct ShopHere {
    /// The Leatherworker's Bench's tools, if at one.
    pub(super) bench: Option<Vec<Item>>,
    pub(super) town: bool,
    /// The Vat used, to tan: where it is kept and what it holds.
    pub(super) vat: Option<(BenchKey, BenchTools)>,
    pub(super) vat_room: bool,
    /// The Leatherworker's Bench faced, whose tools wear first.
    pub(super) faced: Option<(BenchKey, Craft)>,
}

impl ShopHere {
    /// As the rules take it.
    pub(super) fn shop(&self) -> Leathershop<'_> {
        Leathershop {
            bench: self.bench.as_deref(),
            town: self.town,
            tannery: self.vat.is_some(),
            vat_room: self.vat_room,
        }
    }
}

/// The Vat someone at `stand` uses: the Tannery at `bench` they face, or
/// with none asked the town's; `Err` if neither is there.
pub(crate) fn vat_here(
    stand: Stand,
    world: &mut ServerWorld,
    bench: Option<(i64, i64)>,
) -> Result<(BenchKey, BenchTools), ()> {
    let visit = stand.visit.ok_or(())?;
    let key = match bench {
        Some(asked) => stand.asked_bench(Craft::Tannery, asked).ok_or(())?.key,
        None => {
            let site = visit.site().ok_or(())?;
            if !town_tannery(site.kind()) {
                return Err(());
            }
            (visit.id(), 0, TOWN_VAT)
        }
    };
    Ok((key, bench_tools(world, key, Craft::Tannery)))
}

/// The workshop someone at `stand` working for `whose` is at for `order`
/// (a player, or a hireling for its owner: companions' home plan PR 12a);
/// `Err` if it asks for a bench they aren't at, facing it, or tans away
/// from any Tannery.
pub(super) fn leathershop_here(
    (stand, whose): (Stand, Id),
    world: &mut ServerWorld,
    order: &LeatherworkOrder,
) -> Result<ShopHere, ()> {
    let mut here = ShopHere {
        bench: None,
        town: false,
        vat: None,
        vat_room: false,
        faced: stand.faced_bench(order.bench),
    };
    let in_town = stand.site_kind().is_some_and(town_leather_bench);
    if let LeatherJob::Tan { .. } = order.job {
        let (key, tools) = vat_here(stand, world, order.bench)?;
        here.vat_room = has_room(&tools.vat, whose);
        here.vat = Some((key, tools));
        return Ok(here);
    }
    if let Some(asked) = order.bench {
        let bench = stand.asked_bench(Craft::LeatherBench, asked).ok_or(())?;
        here.bench = Some(bench_tools(world, bench.key, bench.craft).tools().to_vec());
        return Ok(here);
    }
    here.town = in_town;
    Ok(here)
}
