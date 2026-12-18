//! One glassblowing or pottery run with anyone's hands
//! (`connections::hands::Hands`, companions' home plan PR 12b): a
//! player's, or a hireling's working for its owner. Checked at the workshop
//! from where they stand (`shop.rs`), then done (`glass_land.rs`,
//! `pottery_land.rs`) with its chance and luck rolled; each tool's
//! sub-skill practised and the tool worn.

use bevy::prelude::*;
use shared::glassblowing::{GLASS_PRACTICE, GlassChecked, GlassblowingOrder};
use shared::pottery::{POTTERY_PRACTICE, PotChecked, PotteryOrder};
use shared::protocol::Crafted;

use super::shop::{Here, glassworks_here, potshop_here};
use super::{glass_land, pottery_land, rolls};
use crate::ServerWorld;
use crate::connections::bench::wear_tool;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;

/// The Glass Furnace and one run of `order` checked, or `None` if it can't
/// be run now.
pub(crate) fn check_glass(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &GlassblowingOrder,
) -> Option<(Here, GlassChecked)> {
    let Ok(here) = glassworks_here(stand, world, order.bench) else {
        debug!("Not glassblowing: not at the Glass Furnace asked for");
        return None;
    };
    let checked = (hands.inventory()).check_glassblowing(order, &here.glassworks(), hands.skills());
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not glassblowing: {why:?}");
            None
        }
    }
}

/// Does one checked glassblowing run: what it made, or `None` if what it
/// uses changed.
pub(crate) fn glass_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&Here, &GlassChecked),
    tick: u64,
) -> Option<Crafted> {
    let made = glass_land::land_checked(hands, world, checked, rolls())?;
    for tool in checked.tools() {
        hands.practise(tool.sub_skill(), GLASS_PRACTICE, tick);
        let kind = tool.item();
        wear_tool(hands, world, here.faced, |item| kind == Some(item.kind));
    }
    Some(made)
}

/// The Potter's Wheel or Kiln and one run of `order` checked, or `None` if
/// it can't be run now.
pub(crate) fn check_pottery(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &PotteryOrder,
) -> Option<(Here, PotChecked)> {
    let Ok(here) = potshop_here(stand, world, order.bench) else {
        debug!("Not at pottery: not at the bench asked for");
        return None;
    };
    let checked = (hands.inventory()).check_pottery(order, &here.potshop(), hands.skills());
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at pottery: {why:?}");
            None
        }
    }
}

/// Does one checked pottery run: what it made, or `None` if what it uses
/// changed.
pub(crate) fn pottery_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&Here, &PotChecked),
    tick: u64,
) -> Option<Crafted> {
    let made = pottery_land::land_checked(hands, world, checked, rolls())?;
    for tool in checked.parts().tools() {
        hands.practise(tool.sub_skill(), POTTERY_PRACTICE, tick);
        let kind = tool.item();
        wear_tool(hands, world, here.faced, |item| kind == Some(item.kind));
    }
    Some(made)
}
