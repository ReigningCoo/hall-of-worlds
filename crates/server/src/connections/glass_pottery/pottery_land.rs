//! One run of a pottery order landing (glass and pottery plan PR 4), its
//! chance and luck rolled (`pottery::rolled`):
//! - a forming takes the clay with its waste (the rest kept) and its Sand
//!   or Grog, and gives Greenware;
//! - a firing takes the Greenware and the glaze and colourant it needs, and
//!   gives the pot.
//!
//! A failure uses up half of each (`take::spent`), so the one piece of
//! Greenware in it is lost.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::pottery::{PotChecked, Temper, fire, form, rolled};
use shared::protocol::Crafted;

use super::given;
use super::take::{spent, take_count, take_grams, take_kind};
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
    let failed = quality.is_none();
    let made_at = Some(world.made_now());
    let parts = checked.parts();
    match checked {
        PotChecked::Form { planned, used, .. } => {
            let used = *used;
            let temper = match parts.with_forming(|forming| forming.temper()) {
                Some(Temper::Sand) => Some(ItemKind::Sand),
                Some(Temper::Grog) => Some(ItemKind::Grog),
                None => None,
            };
            if !take_grams(hands, &parts.piece, used.clay, failed) {
                return None;
            }
            if let Some(kind) = temper
                && !take_kind(hands, kind, spent(used.temper, failed))
            {
                return None;
            }
            let Some(quality) = quality else {
                return Some(Crafted::Failed);
            };
            let history = planned.history.clone();
            let made = parts.with_forming(|forming| {
                form(
                    forming,
                    used,
                    history,
                    quality,
                    (parts.rolls, new_id()),
                    made_at,
                )
            });
            let made = (made
                .inspect_err(|why| warn!("Formed nothing from a checked order: {why:?}")))
            .ok()?;
            Some(given(hands, world, vec![made]))
        }
        PotChecked::Fire { used, .. } => {
            let greenware = &parts.piece;
            let mut took = take_count(hands, greenware.id, spent(greenware.count(), failed));
            if let Some(glaze) = &parts.glaze {
                took &= take_count(hands, glaze.id, spent(used.glaze, failed));
            }
            if let Some(colourant) = &parts.colourant {
                took &= take_count(hands, colourant.id, spent(used.colourant, failed));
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
