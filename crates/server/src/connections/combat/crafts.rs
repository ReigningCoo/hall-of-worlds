//! The crafts' abilities started and landed (`start_ability`,
//! `land_ability`): Alchemy, Cook, Woodwork, Smith, Leatherwork, Tailor
//! Jewellery, Glassblowing and Pottery, each run from the order its client
//! kept; and Repair (`bench/repair.rs`), aimed at the item to mend. Also
//! Disarm Trap's and Set Trap's landing (`sites::traps`, asked for as
//! `TrapAsk`s), and Tame's (`tame.rs`).

use shared::ability::Ability;

use crate::ServerWorld;
use crate::combat::Act;
use crate::connections::{
    Client, alchemy, bench, cook, glass_pottery, jewellery, leatherwork, smith, tailor, woodwork,
};

/// A craft's ability started: whether the client is still there, and what
/// it cost; `None` for any other ability.
pub(super) fn start_craft(
    ability: Ability,
    client: &mut Client,
    world: &mut ServerWorld,
    target: Option<shared::id::Id>,
) -> Option<(bool, u32)> {
    Some(match ability {
        Ability::Alchemy => alchemy::start_alchemy(client, world),
        Ability::Cook => cook::start_cook(client, world),
        Ability::Woodwork => woodwork::start_woodwork(client, world),
        Ability::Smith => smith::start_smith(client, world),
        Ability::Leatherwork => leatherwork::start_leatherwork(client, world),
        Ability::Tailor => tailor::start_tailor(client, world),
        Ability::Jewellery => jewellery::start_jewellery(client, world),
        Ability::Glassblowing => glass_pottery::start_glass(client, world),
        Ability::Pottery => glass_pottery::start_pottery(client, world),
        Ability::Repair => bench::start_repair(client, world, target),
        _ => return None,
    })
}

/// A craft's run landed: `false` if the client has gone; `None` for any
/// other act.
pub(super) fn land_craft(
    (act, target): (&Act, shared::id::Id),
    client: &mut Client,
    world: &mut ServerWorld,
) -> Option<bool> {
    Some(match act {
        Act::Alchemy => alchemy::land_alchemy(client, world),
        Act::Cook => cook::land_cook(client, world),
        Act::Woodwork => woodwork::land_woodwork(client, world),
        Act::Smith => smith::land_smith(client, world),
        Act::Leatherwork => leatherwork::land_leatherwork(client, world),
        Act::Tailor => tailor::land_tailor(client, world),
        Act::Jewellery => jewellery::land_jewellery(client, world),
        Act::Glassblow => glass_pottery::land_glass(client, world),
        Act::Pottery => glass_pottery::land_pottery(client, world),
        Act::Repair(item) => bench::land_repair(client, world, *item),
        Act::DisarmTrap(place, id) => crate::sites::traps::land_disarm(client, world, *place, *id),
        Act::SetTrap(order) => crate::sites::traps::land_set(client, world, *order),
        Act::Tame(size) => crate::connections::tame::land_tame(client, world, target, *size),
        _ => return None,
    })
}
