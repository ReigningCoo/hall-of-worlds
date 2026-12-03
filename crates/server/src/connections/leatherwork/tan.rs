//! One tanning landing (`leatherwork.rs`, leatherwork plan PR 5): the hide
//! and what is taken of each stack going in (bottles of oil given back
//! empty), the chance and luck rolled (`tanning::rolled`), and the hide put
//! into the Vat to soak on world time (`Soaking`), its owner kept in a
//! town's virtual Vat.

use shared::brewing::brewed_into;
use shared::crafting_bench::BenchTools;
use shared::leatherwork::TanJobChecked;
use shared::protocol::Leathered;
use shared::tanning::{Soaking, VatHide, rolled};

use super::shop::TOWN_VAT;
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::give::give;
use crate::ids::new_id;
use crate::sites::{BenchKey, keep_bench};

/// Lands a checked tanning into the Vat kept at `key`, with these chance
/// and luck rolls.
pub(super) fn land_tan(
    client: &mut Client,
    world: &mut ServerWorld,
    checked: &TanJobChecked,
    (key, mut tools): (BenchKey, BenchTools),
    (chance_roll, luck_roll): (u32, u32),
) -> Leathered {
    client.inventory.take_one(checked.hide.id, &mut new_id);
    for taken in &checked.checked.taken {
        let agent = &checked.agents[taken.index];
        if agent.bottle().is_some() {
            for _ in 0..taken.count {
                if let Some(bottle) = client.inventory.take_one(agent.id, &mut new_id) {
                    give(client, world, brewed_into(bottle, None));
                }
            }
            continue;
        }
        let lifted = client
            .inventory
            .lift_count(agent.id, taken.count, &mut new_id);
        lifted.and_then(|lifted| client.inventory.hand_over(lifted));
    }
    let quality = rolled(&checked.planned, chance_roll, luck_roll);
    let soaking = Soaking::start(&checked.checked, quality, world.made_now().minute);
    let owner = (key.2 == TOWN_VAT).then(|| client.entity_id());
    tools.vat.push(VatHide { owner, soaking });
    keep_bench(world, key, tools);
    Leathered::Soaking {
        tannage: checked.checked.tannage,
        minutes: checked.checked.wait,
        spoilt: quality.is_none(),
    }
}
