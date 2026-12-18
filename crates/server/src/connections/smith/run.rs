//! One smithing run with anyone's hands (`connections::hands::Hands`,
//! companions' home plan PR 12a): a player's, or a hireling's working for
//! its owner. Checked at the smithy from where they stand (`smithy.rs`),
//! then done (`land.rs`); the sub-skills it used practised and every tool
//! worn.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::protocol::Smithed;
use shared::smithing::{SMITH_PRACTICE, SmithChecked, SmithingOrder};

use super::land::land_checked;
use super::smithy::{SmithyHere, smithy_here};
use crate::ServerWorld;
use crate::connections::bench::wear_tool;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;

/// The smithy and one run of `order` checked, or `None` if it can't be run
/// now.
pub(crate) fn check_smith(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &SmithingOrder,
) -> Option<(SmithyHere, SmithChecked)> {
    let Ok(here) = smithy_here(stand, world, order) else {
        debug!("Not smithing: not at the Forge asked for");
        return None;
    };
    let checked = (hands.inventory()).check_smithing(order, &here.smithy(), hands.skills());
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not smithing: {why:?}");
            None
        }
    }
}

/// Does one checked run: what it made, or `None` if what it uses changed.
pub(crate) fn smith_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&SmithyHere, &SmithChecked),
    tick: u64,
) -> Option<Smithed> {
    let made = land_checked(hands, world, checked)?;
    for path in checked.practised() {
        hands.practise(path, SMITH_PRACTICE, tick);
    }
    wear_tools(hands, world, here, checked);
    Some(made)
}

/// Wears every tool each step used (`tool_wear`): the Forge's, else carried;
/// the Small Anvil where it stood in for an anvil.
fn wear_tools(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    here: &SmithyHere,
    checked: &SmithChecked,
) {
    for step in &checked.steps {
        for &kind in step.step.tools() {
            let kind = match kind == ItemKind::Anvil && step.small_anvil {
                true => ItemKind::SmallAnvil,
                false => kind,
            };
            wear_tool(hands, world, here.faced, |item| item.kind == kind);
        }
    }
}
