//! One tailoring run with anyone's hands (`connections::hands::Hands`,
//! companions' home plan PR 12a): a player's, or a hireling's working for
//! its owner. Checked at the workshop from where they stand (`shop.rs`),
//! then done (`land.rs`); each step's sub-skill practised and its tool
//! worn (none where a Loom or Spinning Wheel itself served).

use bevy::prelude::*;
use shared::alchemy::CERTAIN;
use shared::protocol::Tailored;
use shared::rng::Seed;
use shared::skill::Skills;
use shared::tailoring::{TAILOR_PRACTICE, TailorChecked, TailoringOrder, Tool, run_ticks};

use super::land;
use super::shop::{ShopHere, tailorshop_here};
use crate::ServerWorld;
use crate::connections::bench::wear_tool;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;
use crate::ids::new_id;

/// The workshop and one run of `order` checked, or `None` if it can't be
/// run now.
pub(crate) fn check_tailor(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &TailoringOrder,
) -> Option<(ShopHere, TailorChecked)> {
    let Ok(here) = tailorshop_here(stand, world, order) else {
        debug!("Not at tailoring: not at the bench asked for");
        return None;
    };
    match (hands.inventory()).check_tailoring(order, &here.shop(), hands.skills()) {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at tailoring: {why:?}");
            None
        }
    }
}

/// How long a checked run takes (a Spindle quicker at a Spinning Wheel).
pub(crate) fn tailor_ticks(here: &ShopHere, checked: &TailorChecked, skills: &Skills) -> u64 {
    run_ticks(checked.steps(), skills, here.shop().wheel())
}

/// Does one checked run: what it made, or `None` if what it uses changed.
pub(crate) fn tailor_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&ShopHere, &TailorChecked),
    tick: u64,
) -> Option<Tailored> {
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let rolls = (
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
    );
    let made = match checked {
        TailorChecked::Process(checked) => land::land_process(hands, world, checked, rolls),
        TailorChecked::Make(checked) => land::land_make(hands, world, checked, rolls)?,
    };
    for step in checked.steps() {
        hands.practise(step.tool.sub_skill(), TAILOR_PRACTICE, tick);
        let tool = step.tool;
        if !here.shop().wears_tool(step) {
            continue;
        }
        wear_tool(hands, world, here.faced, |item| {
            Tool::of_item(item) == Some(tool)
        });
    }
    Some(made)
}
