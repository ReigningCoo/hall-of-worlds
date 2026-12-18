//! One jewellery run with anyone's hands (`connections::hands::Hands`,
//! companions' home plan PR 12b): a player's, or a hireling's working for
//! its owner. Checked at the workshop from where they stand (`shop.rs`),
//! then done (`land.rs`) with its chance and luck rolled; each step's
//! sub-skill practised and its tool worn. Gem Cutting is learned on first
//! working at a Lapidary Wheel, as its Lap is no item.

use bevy::prelude::*;
use shared::alchemy::CERTAIN;
use shared::jewellery::{GEM_CUTTING, JEWEL_PRACTICE, JewelChecked, JewelleryOrder, run_ticks};
use shared::protocol::Jewelled;
use shared::rng::Seed;
use shared::skill::{SkillId, Skills};

use super::land::land_checked;
use super::shop::{ShopHere, jewelshop_here};
use crate::ServerWorld;
use crate::connections::bench::wear_tool;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;
use crate::ids::new_id;

/// The workshop and one run of `order` checked, or `None` if it can't be
/// run now.
pub(crate) fn check_jewellery(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &JewelleryOrder,
) -> Option<(ShopHere, JewelChecked)> {
    let Ok(here) = jewelshop_here(stand, world, order) else {
        debug!("Not at jewellery: not at the bench asked for");
        return None;
    };
    let checked = (hands.inventory()).check_jewellery(order, &here.shop(), hands.skills());
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at jewellery: {why:?}");
            None
        }
    }
}

/// Whether `order` is worked at a Lapidary Wheel from `stand`.
pub(crate) fn at_lapidary(stand: Stand, world: &mut ServerWorld, order: &JewelleryOrder) -> bool {
    jewelshop_here(stand, world, order).is_ok_and(|here| here.lapidary)
}

/// Gem Cutting learned on first working `at_lapidary`: whether it was new.
pub(crate) fn learn_gem_cutting(hands: &mut impl Hands, at_lapidary: bool, tick: u64) -> bool {
    let Some(id) = SkillId::find(GEM_CUTTING) else {
        return false;
    };
    if !at_lapidary || hands.skills().knows(id) {
        return false;
    }
    hands.practise(GEM_CUTTING, 1, tick);
    true
}

/// How long one checked run takes.
pub(crate) fn jewellery_ticks(checked: &JewelChecked, skills: &Skills) -> u64 {
    let (chain, cutting) = (checked.links_chain(), checked.cutting());
    run_ticks(&checked.steps, chain, cutting, skills)
}

/// Does one checked run: what it made, or `None` if what it uses changed.
pub(crate) fn jewellery_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&ShopHere, &JewelChecked),
    tick: u64,
) -> Option<Jewelled> {
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let rolls = (
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
    );
    let made = land_checked(hands, world, (here, checked), rolls)?;
    for step in &checked.steps {
        hands.practise(step.tool.sub_skill(), JEWEL_PRACTICE, tick);
        let tool = step.tool.item();
        wear_tool(hands, world, here.faced, |item| tool == Some(item.kind));
    }
    Some(made)
}
