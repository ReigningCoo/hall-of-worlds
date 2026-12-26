//! Whether a hearth's or fireplace's fire burns now.

use shared::furniture::Holder;

use super::{BenchKey, bench_tools, fireside};
use crate::ServerWorld;

/// Whether the piece kept at `key` holds a fire burning at `now` (the fires'
/// clock, `campfires::fire_now`).
pub(crate) fn fire_lit(world: &mut ServerWorld, key: BenchKey, holder: Holder, now: u64) -> bool {
    match holder {
        Holder::Bench(craft) => craft.is_fired() && bench_tools(world, key, craft).is_lit(now),
        Holder::Fire(fireplace) => fireside(world, key, fireplace).is_lit(now),
        Holder::Casks(_) | Holder::Bottles(_) | Holder::Bar(_) | Holder::Store(_) => false,
    }
}
