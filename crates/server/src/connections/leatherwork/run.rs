//! One leatherwork run with anyone's hands (`connections::hands::Hands`,
//! companions' home plan PR 12a): a player's, or a hireling's working for
//! its owner. Checked at the workshop from where they stand (`shop.rs`),
//! then done: a hide into the Vat (`tan.rs`, kept for whose work it is in a
//! town's) or a making (`make.rs`); the sub-skills practised and the tools
//! worn.

use bevy::prelude::*;
use shared::alchemy::CERTAIN;
use shared::leatherwork::{LEATHER_PRACTICE, LeatherChecked, LeatherworkOrder, Tool};
use shared::protocol::Leathered;
use shared::rng::Seed;
use shared::tanning::{TAN_PRACTICE, TANNING};

use super::shop::{ShopHere, leathershop_here};
use super::{make, tan};
use crate::ServerWorld;
use crate::connections::bench::wear_tool;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;
use crate::ids::new_id;

/// The workshop and one run of `order` checked, or `None` if it can't be
/// run now.
pub(crate) fn check_leatherwork(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &LeatherworkOrder,
) -> Option<(ShopHere, LeatherChecked)> {
    let Ok(here) = leathershop_here((stand, hands.whose()), world, order) else {
        debug!("Not at leatherwork: not at the bench asked for");
        return None;
    };
    match (hands.inventory()).check_leatherwork(order, &here.shop(), hands.skills()) {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at leatherwork: {why:?}");
            None
        }
    }
}

/// Does one checked run: what it made, or `None` if what it uses changed.
pub(crate) fn leatherwork_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (ShopHere, LeatherChecked),
    tick: u64,
) -> Option<Leathered> {
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let rolls = (
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
    );
    match checked {
        LeatherChecked::Tan(checked) => {
            let vat = here.vat?;
            let made = tan::land_tan(hands, world, &checked, vat, rolls);
            hands.practise(TANNING, TAN_PRACTICE, tick);
            Some(made)
        }
        LeatherChecked::Make(checked) => {
            let made = make::land_make(hands, world, &checked, rolls)?;
            for step in &checked.steps {
                hands.practise(step.tool.sub_skill(), LEATHER_PRACTICE, tick);
                let tool = step.tool;
                wear_tool(hands, world, here.faced, |item| {
                    Tool::of_item(item) == Some(tool)
                });
            }
            Some(made)
        }
    }
}
