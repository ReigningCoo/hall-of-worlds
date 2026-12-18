//! Where a glassblower or potter is working (glass and pottery plan PR 4),
//! checked before each run: the bench asked for (the order's `bench`), which
//! they must face, with its tools and whether it is lit (a Glass Furnace or
//! Kiln lit by Make Campfire and fed with kindling, as a hearth); else a
//! town's virtual ones (a Glassworks' Glass Furnace, a Potter's wheel and
//! kiln: every tool, always lit); else nothing hot to work at.

use shared::crafting_bench::{Craft, town_glass_furnace, town_kiln, town_potters_wheel};
use shared::glassblowing::Glassworks;
use shared::item::Item;
use shared::pottery::Potshop;
use shared::site::BuildingKind;

use crate::ServerWorld;
use crate::connections::stand::Stand;
use crate::sites::campfires::fire_now;
use crate::sites::{BenchKey, bench_tools, town_buildings};

/// A workshop found, owning what `Glassworks` and `Potshop` borrow.
#[derive(Default)]
pub(crate) struct Here {
    /// The bench's tools, if at a Glass Furnace or Potter's Wheel.
    pub(super) bench: Option<Vec<Item>>,
    /// At a Potter's Wheel (pottery) or a Kiln, real or a town's.
    pub(super) wheel: bool,
    pub(super) kiln: bool,
    /// Whether the Glass Furnace or Kiln faced is lit.
    pub(super) lit: bool,
    /// In a town with a Glassworks (glass) or a Potter (pottery).
    pub(super) town: bool,
    /// The bench faced when the order asked for one, whose tools are worn.
    pub(super) faced: Option<(BenchKey, Craft)>,
}

impl Here {
    /// As glassblowing's rules take it.
    pub(super) fn glassworks(&self) -> Glassworks<'_> {
        Glassworks {
            bench: self.bench.as_deref(),
            town: self.town,
            lit: self.lit,
        }
    }

    /// As pottery's rules take it.
    pub(super) fn potshop(&self) -> Potshop<'_> {
        Potshop {
            bench: self.bench.as_deref(),
            wheel: self.wheel,
            kiln: self.kiln,
            lit: self.lit || self.town,
            town: self.town,
        }
    }
}

/// The bench of one of `crafts` faced from `stand` at `asked`, as found: its
/// craft, tools and whether it is lit; `Err` if they aren't facing one.
fn faced(
    stand: Stand,
    world: &mut ServerWorld,
    asked: (i64, i64),
    crafts: &[Craft],
) -> Result<(Craft, Vec<Item>, bool), ()> {
    let bench = stand.bench_faced().ok_or(())?;
    if !crafts.contains(&bench.craft) || !bench.piece.cells().any(|cell| cell == asked) {
        return Err(());
    }
    let now = fire_now(world);
    let tools = bench_tools(world, bench.key, bench.craft);
    Ok((bench.craft, tools.tools().to_vec(), tools.is_lit(now)))
}

/// The town's shops, if `stand` is in a town.
fn town_shops(
    stand: Stand,
    world: &mut ServerWorld,
) -> Option<(shared::poi::PoiKind, Vec<BuildingKind>)> {
    let visit = stand.visit?;
    let kind = visit.site()?.kind();
    let poi = *visit.poi()?;
    let looks = town_buildings(world, &poi);
    Some((kind, looks.iter().map(|look| look.kind).collect()))
}

/// Where someone at `stand` glassblows for an order asking for `bench`.
pub(super) fn glassworks_here(
    stand: Stand,
    world: &mut ServerWorld,
    bench: Option<(i64, i64)>,
) -> Result<Here, ()> {
    let mut here = Here {
        faced: stand.faced_bench(bench),
        ..Here::default()
    };
    if let Some(asked) = bench {
        let (_, tools, lit) = faced(stand, world, asked, &[Craft::GlassFurnace])?;
        here.bench = Some(tools);
        here.lit = lit;
        return Ok(here);
    }
    if let Some((kind, shops)) = town_shops(stand, world) {
        here.town = town_glass_furnace(kind, &shops);
    }
    Ok(here)
}

/// Where someone at `stand` works clay for an order asking for `bench`.
pub(super) fn potshop_here(
    stand: Stand,
    world: &mut ServerWorld,
    bench: Option<(i64, i64)>,
) -> Result<Here, ()> {
    let mut here = Here {
        faced: stand.faced_bench(bench),
        ..Here::default()
    };
    if let Some(asked) = bench {
        let crafts = [Craft::PottersWheel, Craft::Kiln];
        let (craft, tools, lit) = faced(stand, world, asked, &crafts)?;
        match craft {
            Craft::PottersWheel => {
                here.wheel = true;
                here.bench = Some(tools);
            }
            _ => {
                here.kiln = true;
                here.lit = lit;
            }
        }
        return Ok(here);
    }
    if let Some((kind, shops)) = town_shops(stand, world) {
        here.town = town_potters_wheel(kind, &shops);
        here.wheel = here.town;
        here.kiln = town_kiln(kind, &shops);
    }
    Ok(here)
}
