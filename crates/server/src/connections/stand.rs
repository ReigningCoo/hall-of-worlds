//! Where someone works a craft from (companions' home plan PRs 11 and
//! 12a): the level they are on (a player's visit, or their owner's for a
//! hireling there), where they stand and face, how big they are and where
//! in the world. A bench, fire or water is found from it as the player
//! would find it; what lies in reach from it (`crate::ground::Reach`).

use shared::crafting_bench::Craft;
use shared::creature::Size;
use shared::facing::Heading;
use shared::spot::Spot;

use super::Client;
use crate::ground::Reach;
use crate::sites::{BenchHere, BenchKey, Visit};

/// Someone at work. `visit` `None`: nowhere on a level (a hireling kept
/// away at the inn), cold, no bench.
#[derive(Clone, Copy)]
pub(crate) struct Stand<'a> {
    pub(crate) visit: Option<&'a Visit>,
    pub(crate) spot: Spot,
    pub(crate) heading: Heading,
    pub(crate) size: Size,
    pub(crate) world_position: (i64, i64),
}

impl<'a> Stand<'a> {
    /// A player where they are.
    pub(crate) fn of(client: &'a Client) -> Self {
        let visit = client.visit.as_ref();
        Self {
            visit,
            spot: visit.map(Visit::spot).unwrap_or_default(),
            heading: client.heading,
            size: client.size(),
            world_position: client.world_position(),
        }
    }

    /// The crafting bench faced, if any.
    pub(crate) fn bench_faced(&self) -> Option<BenchHere> {
        self.visit?.bench_faced_from(self.spot, self.heading)
    }

    /// The bench faced when an order asked to work at the one at `asked`
    /// (its tools are used, and worn, before carried ones).
    pub(crate) fn faced_bench(&self, asked: Option<(i64, i64)>) -> Option<(BenchKey, Craft)> {
        asked?;
        let bench = self.bench_faced()?;
        Some((bench.key, bench.craft))
    }

    /// The bench faced, if it is a `craft` covering the cell `asked`.
    pub(crate) fn asked_bench(&self, craft: Craft, asked: (i64, i64)) -> Option<BenchHere> {
        let bench = self.bench_faced()?;
        (bench.craft == craft && bench.piece.cells().any(|cell| cell == asked)).then_some(bench)
    }

    /// The site's kind, on a site's level.
    pub(crate) fn site_kind(&self) -> Option<shared::poi::PoiKind> {
        Some(self.visit?.site()?.kind())
    }

    /// What lies in reach from here, on a level.
    pub(crate) fn reach(&self) -> Option<Reach> {
        let visit = self.visit?;
        Some(Reach {
            site: visit.ground_site(),
            index: visit.index(),
            at: self.spot,
            size: self.size,
        })
    }
}
