//! One run of a pottery order landing (glass and pottery plan PR 4), its
//! chance and luck rolled (`pottery::rolled`):
//! - a forming takes the clay with its waste (the rest kept) and its Sand
//!   or Grog, and gives Greenware;
//! - a firing takes the Greenware and the glaze and colourant it needs, and
//!   gives the pot.
//!
//! A failure uses up what it took.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::pottery::{PotChecked, Temper, clay_use, fire, fire_use, form, rolled};
use shared::protocol::Crafted;

use super::given;
use super::take::{take_count, take_grams, take_kind};
use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// Lands a checked run with these chance and luck rolls: what it made, or
/// `None` if what it uses no longer gives enough.
pub(super) fn land_checked(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &PotChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Crafted> {
    let quality = rolled(checked.planned(), chance_roll, luck_roll);
    let made_at = Some(world.made_now());
    let parts = checked.parts();
    match checked {
        PotChecked::Form { planned, .. } => {
            let work_piece = new_id();
            let used = parts.with_forming(|forming| clay_use(forming, work_piece));
            let used = used.ok()?;
            let temper = match parts.with_forming(|forming| forming.temper()) {
                Some(Temper::Sand) => Some(ItemKind::Sand),
                Some(Temper::Grog) => Some(ItemKind::Grog),
                None => None,
            };
            if !take_grams(hands, &parts.piece, used.clay) {
                return None;
            }
            if let Some(kind) = temper
                && !take_kind(hands, kind, used.temper)
            {
                return None;
            }
            let Some(quality) = quality else {
                return Some(Crafted::Failed);
            };
            let history = planned.history.clone();
            let made = parts
                .with_forming(|forming| form(forming, used, history, quality, work_piece, made_at));
            let made = (made
                .inspect_err(|why| warn!("Formed nothing from a checked order: {why:?}")))
            .ok()?;
            Some(given(hands, world, vec![made]))
        }
        PotChecked::Fire { .. } => {
            let used = parts.with_firing(fire_use).ok()?;
            let greenware = &parts.piece;
            let mut took = take_count(hands, greenware.id, greenware.count());
            if let Some(glaze) = &parts.glaze {
                took &= take_count(hands, glaze.id, used.glaze);
            }
            if let Some(colourant) = &parts.colourant {
                took &= take_count(hands, colourant.id, used.colourant);
            }
            if !took {
                return None;
            }
            let Some(quality) = quality else {
                return Some(Crafted::Failed);
            };
            let wearer = hands.inventory().creature;
            let made =
                parts.with_firing(|firing| fire(firing, quality, wearer, made_at, &mut new_id));
            let made = (made
                .inspect_err(|why| warn!("Fired nothing from a checked order: {why:?}")))
            .ok()?;
            Some(given(hands, world, vec![made]))
        }
    }
}
