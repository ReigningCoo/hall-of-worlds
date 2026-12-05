//! Tools wearing as they are used (durability plan PR 4): each crafting
//! step or felling wears the tool that counted for it, the bench's when the
//! bench's was used (`shared::durability`'s `best_tool`, as the crafts look
//! them up), else the best carried one. A town's virtual tools never wear.

use shared::crafting_bench::Craft;
use shared::item::Item;

use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::{BenchKey, bench_tools, keep_bench};

/// The crafting bench faced, when an order asked to work at the one at
/// `asked` (its tools are used before carried ones).
pub(in crate::connections) fn faced_bench(
    client: &Client,
    asked: Option<(i64, i64)>,
) -> Option<(BenchKey, Craft)> {
    asked?;
    let bench = client.visit.as_ref()?.bench_faced(client.heading)?;
    Some((bench.key, bench.craft))
}

/// Wears the tool that `is` one by a step's use: the bench's best usable
/// one, else the best usable one carried. Whether one was found (the caller
/// sends the inventory, which may have changed).
pub(in crate::connections) fn wear_tool(
    client: &mut Client,
    world: &mut ServerWorld,
    bench: Option<(BenchKey, Craft)>,
    is: impl Fn(&Item) -> bool,
) -> bool {
    if let Some((key, craft)) = bench {
        let mut tools = bench_tools(world, key, craft);
        if tools.has_usable(&is) {
            if tools.wear_tool(&is) {
                keep_bench(world, key, tools);
            }
            return true;
        }
    }
    let worn = client.inventory.wear_carried_tool(is);
    client.unsaved |= worn;
    worn
}
