//! Pila and angons stopped by a shield (shields plan PR 4, owner 2026-12-01):
//! their long iron shanks bend into the shield, so the bearer wrenches them
//! out and drops them, defending worse meanwhile (`pierced`).

use crate::bonus::{Bonus, Effect, EndsOn, PER_CENT, Source, Stat};
use crate::item::Item;
use crate::item_form::ItemForm;

use super::entangle::ms_ticks;

/// How long a pilum stopped by a shield lowers Defence, in seconds.
pub const PIERCED_SECONDS: u64 = 5;

/// How much lower Defence is meanwhile, in percent.
pub const PIERCED_PERCENT: i32 = 30;

/// Whether this thrown thing sticks in a shield that stops it: a pilum or an
/// angon.
pub fn pierces_shields(item: &Item) -> bool {
    match &item.form {
        Some(ItemForm::Blade(blade)) => matches!(blade.name(), "Pilum" | "Angon"),
        _ => false,
    }
}

/// Defence lower by `PIERCED_PERCENT` for `PIERCED_SECONDS` from `now` (in
/// action ticks), as `bonus::Source::ShieldPierced`.
pub fn pierced(now: u64) -> Effect {
    Effect {
        source: Source::ShieldPierced,
        bonuses: vec![Bonus::percent(Stat::Defence, -PIERCED_PERCENT * PER_CENT)],
        start: now,
        end: Some(now + ms_ticks(PIERCED_SECONDS * 1000)),
        ends_on: EndsOn::NOTHING,
    }
}
