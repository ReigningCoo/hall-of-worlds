//! One woodworking run with anyone's hands (`connections::hands::Hands`,
//! companions' home plan PR 12a): a player's, or a hireling's working for
//! its owner. Checked at the workshop from where they stand
//! (`shop.rs`), then done: a processing step turns a log, stave or billet
//! into pieces and kindling, a making makes its item (`make.rs`); each
//! step's sub-skill practised and its tool worn.

use bevy::prelude::*;
use shared::alchemy::CERTAIN;
use shared::item::Item;
use shared::protocol::Woodworked;
use shared::rng::Seed;
use shared::woodwork::{Tool, WOOD_PRACTICE, WoodChecked, WoodworkOrder, process};

use super::make::land_make;
use super::shop::{ShopHere, workshop_here};
use crate::ServerWorld;
use crate::connections::bench::wear_tool;
use crate::connections::hands::{Hands, take_piece};
use crate::connections::stand::Stand;
use crate::ids::new_id;

/// The workshop and one run of `order` checked, or `None` if it can't be
/// run now.
pub(crate) fn check_woodwork(
    stand: Stand,
    hands: &impl Hands,
    world: &mut ServerWorld,
    order: &WoodworkOrder,
) -> Option<(ShopHere, WoodChecked)> {
    let Ok(here) = workshop_here(stand, hands, world, order) else {
        debug!("Not woodworking: not at the Workbench asked for");
        return None;
    };
    let checked = (hands.inventory()).check_woodwork(order, &here.workshop(), hands.skills());
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not woodworking: {why:?}");
            None
        }
    }
}

/// Does one checked run: what it made, or `None` if what it uses changed.
pub(crate) fn woodwork_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&ShopHere, WoodChecked),
    tick: u64,
) -> Option<Woodworked> {
    match checked {
        WoodChecked::Process(checked) => {
            let made_at = Some(world.made_now());
            let input = take_piece(hands, world, checked.input.id)?;
            let done = process(
                checked.processing,
                &input,
                checked.root,
                here.today,
                made_at,
                &mut new_id,
            );
            let Some(done) = done else {
                hands.give(world, input);
                return None;
            };
            let made = Woodworked::Processed {
                blank: checked.processing.makes(),
                pieces: done.pieces.len() as u32,
                kindling: done.kindling.as_ref().map_or(0, Item::count),
            };
            if let Some(first) = done.pieces.first() {
                hands.show_made(first);
            }
            for piece in done.pieces.into_iter().chain(done.kindling) {
                hands.give(world, piece);
            }
            hands.practise(checked.step.tool.sub_skill(), WOOD_PRACTICE, tick);
            wear(hands, world, here, checked.step.tool);
            Some(made)
        }
        WoodChecked::Make(checked) => {
            let mut rng = Seed::new(new_id().seed().value()).rng();
            let chance_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
            let luck_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
            let made = land_make(hands, world, &checked, (chance_roll, luck_roll))?;
            for step in &checked.steps {
                hands.practise(step.tool.sub_skill(), WOOD_PRACTICE, tick);
                wear(hands, world, here, step.tool);
            }
            Some(made)
        }
    }
}

/// Wears the tool a step used (`tool_wear`): the Workbench's, else carried.
fn wear(hands: &mut impl Hands, world: &mut ServerWorld, here: &ShopHere, tool: Tool) {
    wear_tool(hands, world, here.faced, |item| {
        Tool::of_item(item) == Some(tool)
    });
}
