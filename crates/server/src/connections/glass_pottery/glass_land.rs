//! One run of a glassblowing order landing (glass and pottery plan PR 4),
//! its chance and luck rolled (`glassblowing::rolled`):
//! - a melt takes the Sand, Lime, flux, cullet and colourant it needs (an
//!   ingot's grams, the rest kept) and gives Glass stock;
//! - a blowing takes the glass with its moil (the rest kept) and gives the
//!   piece and the moil back as cullet.
//!
//! A failure uses up half of each (`take::spent`).

use bevy::prelude::*;
use shared::glassblowing::{GlassChecked, blow, melted, rolled};
use shared::item::ItemKind;
use shared::protocol::Crafted;

use super::given;
use super::take::{spent, take_amount, take_count, take_grams, take_kind};
use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// Lands a checked run with these chance and luck rolls: what it made, or
/// `None` if what it uses no longer gives enough.
pub(super) fn land_checked(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &GlassChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Crafted> {
    let quality = rolled(checked.planned(), chance_roll, luck_roll);
    let failed = quality.is_none();
    let made_at = Some(world.made_now());
    match checked {
        GlassChecked::Melt { parts, checked, .. } => {
            let mut took = take_kind(hands, ItemKind::Sand, spent(parts.sand, failed))
                && take_kind(hands, ItemKind::Lime, spent(checked.lime, failed));
            if let Some(flux) = &parts.flux {
                took &= take_amount(hands, flux, spent(checked.flux, failed));
            }
            if let Some(colourant) = &parts.colourant {
                took &= take_amount(hands, colourant, spent(checked.colourant, failed));
            }
            for cullet in &parts.cullet {
                took &= match (failed, cullet.count(), cullet.stock()) {
                    // A single piece of cullet is halved by its grams.
                    (true, 1, Some(stock)) => {
                        take_amount(hands, cullet, spent(stock.grams, failed))
                    }
                    (_, count, _) => take_count(hands, cullet.id, spent(count, failed)),
                };
            }
            if !took {
                return None;
            }
            let Some(quality) = quality else {
                return Some(Crafted::Failed);
            };
            let made = melted(checked, quality, made_at, &mut new_id);
            Some(given(hands, world, made))
        }
        GlassChecked::Blow {
            parts,
            used,
            planned,
        } => {
            if !take_grams(hands, &parts.glass, *used, failed) {
                return None;
            }
            let Some(quality) = quality else {
                return Some(Crafted::Failed);
            };
            let wearer = hands.inventory().creature;
            let history = planned.history.clone();
            let blown = parts.with_blowing(|blowing| {
                let id = &mut new_id;
                blow(
                    blowing,
                    *used,
                    history,
                    quality,
                    wearer,
                    parts.rolls,
                    made_at,
                    id,
                )
            });
            let blown = (blown
                .inspect_err(|why| warn!("Blew nothing from a checked order: {why:?}")))
            .ok()?;
            let made = std::iter::once(blown.item).chain(blown.cullet).collect();
            Some(given(hands, world, made))
        }
    }
}
