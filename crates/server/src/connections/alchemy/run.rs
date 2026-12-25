//! One Alchemy run with anyone's hands (`connections::hands::Hands`,
//! companions' home plan PR 12b): a player's, or a hireling's working for
//! its owner. Checked against the bench asked for from where they stand
//! (`alchemy_bench::order_bench`), then done: fungi handled harm as picking
//! them, what it uses taken (`use_up.rs`), chance and luck rolled, a
//! success's lesson learnt (`Hands::learn_lesson`), the product given
//! (`product.rs`), the sub-skills and Herbalism practised and the
//! apparatus worn.

use bevy::prelude::*;
use shared::alchemy::{
    AlchemyOrder, AlchemySkills, CERTAIN, Checked, HERB_PRACTICE, OrderStep, Outcome,
    STEP_PRACTICE, new_salt, new_solid, outcome, run_ticks,
};
use shared::brewing::brewed_into;
use shared::crafting_bench::Craft;
use shared::herb::HERBALISM;
use shared::item::ItemKind;
use shared::protocol::Alchemised;
use shared::rng::Seed;

use super::product::{give_product, marked};
use super::use_up::{use_up, uses_inns};
use crate::ServerWorld;
use crate::connections::alchemy_bench::order_bench;
use crate::connections::bench::wear_tool;
use crate::connections::fungus_harm::fungi_in_order;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;
use crate::ids::new_id;
use crate::sites::BenchKey;

/// One checked run: the bench faced whose apparatus is worn, and the check.
pub(crate) struct AlchemyHere {
    faced: Option<(BenchKey, Craft)>,
    checked: Checked,
}

/// One run of `order` checked, or `None` if it can't be run now.
pub(crate) fn check_alchemy(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &AlchemyOrder,
) -> Option<AlchemyHere> {
    let Ok(bench) = order_bench(stand, world, order) else {
        debug!("Not running alchemy: not at the bench asked for");
        return None;
    };
    let skills = AlchemySkills::of(hands.skills());
    let checked = (hands.inventory()).check_alchemy_at(order, &world.herbs, skills, bench.as_ref());
    match checked {
        Ok(checked) => Some(AlchemyHere {
            faced: stand.faced_bench(order.bench),
            checked,
        }),
        Err(why) => {
            debug!("Not running alchemy: {why:?}");
            None
        }
    }
}

/// How long one run of `order` takes.
pub(crate) fn alchemy_ticks(order: &AlchemyOrder, skills: &shared::skill::Skills) -> u64 {
    let steps: Vec<_> = order.steps.iter().map(OrderStep::apparatus).collect();
    run_ticks(&steps, AlchemySkills::of(skills))
}

/// Does one checked run of `order`: what it made, and the grams of Salt an
/// Alembic left.
pub(crate) fn alchemy_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (order, here): (&AlchemyOrder, &AlchemyHere),
    tick: u64,
) -> (Alchemised, u32) {
    let planned = &here.checked.planned;
    for fungus in fungi_in_order(hands.inventory(), order) {
        hands.handle_fungus(fungus, tick);
    }
    let inns = uses_inns(hands.inventory(), order);
    let bottles = use_up(hands, world, order);
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let chance_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
    let luck_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
    let mut salt = 0;
    let made = match outcome(planned, chance_roll, luck_roll) {
        Outcome::Failed => {
            for bottle in bottles {
                hands.give(world, brewed_into(bottle, None));
            }
            Alchemised::Failed
        }
        Outcome::Made { product, quality } => {
            hands.learn_lesson(planned);
            salt = planned.salt;
            if salt > 0 {
                hands.give(world, marked(new_salt(salt, new_id()), inns));
            }
            if planned.alum > 0 {
                let alum = new_solid(ItemKind::Alum, planned.alum, new_id());
                hands.give(world, marked(alum, inns));
            }
            give_product(hands, world, product, (quality, inns), bottles)
        }
    };
    for apparatus in &planned.practised {
        hands.practise(apparatus.sub_skill(), STEP_PRACTICE, tick);
        let kind = apparatus.item();
        wear_tool(hands, world, here.faced, |item| kind == Some(item.kind));
    }
    let handled = HERB_PRACTICE * here.checked.herbs.len() as u32;
    hands.practise(HERBALISM, handled, tick);
    (made, salt)
}
