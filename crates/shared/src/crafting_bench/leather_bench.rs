//! Leatherworker's Benches (leatherwork plan PR 4): the tools one holds,
//! which sites have one, and towns' virtual one. Wooden, 1 × 2, holding
//! the Round Knife, Awl, Last and Stamps (`leatherwork::Tool`), all of them
//! items, so a bench of its own makes better work, not other work.

use crate::item::ItemKind;
use crate::poi::PoiKind;

/// The leatherwork tools a Leatherworker's Bench holds, one place each, in
/// order: the Round Knife, Awl, Last and Stamps.
pub const LEATHER_BENCH_TOOLS: [ItemKind; 4] = [
    ItemKind::RoundKnife,
    ItemKind::Awl,
    ItemKind::Last,
    ItemKind::Stamps,
];

/// How likely a site of `kind` is to have a Leatherworker's Bench, in
/// percent (Claude's first guesses): farms, which work their own hides, and
/// castles and forts, which keep harness in repair. Leatherworkers'
/// buildings are towns', so virtual (`town_leather_bench`).
pub fn leather_bench_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Farm => 30,
        PoiKind::Castle | PoiKind::Fort => 40,
        _ => 0,
    }
}

/// Whether a site of `kind` gives a virtual Leatherworker's Bench, as
/// `town_hearth` a virtual hearth: towns, whose buildings can't be entered.
/// Every tool (`town_leather_bench_tools`), none of them to take.
pub fn town_leather_bench(kind: PoiKind) -> bool {
    super::town_hearth(kind)
}

/// The tools a town's virtual Leatherworker's Bench has, at Common quality.
pub fn town_leather_bench_tools() -> &'static [ItemKind] {
    &LEATHER_BENCH_TOOLS
}
