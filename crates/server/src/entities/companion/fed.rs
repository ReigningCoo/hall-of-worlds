//! A companion given food or a potion by its owner (companions' home plan
//! PR 7, `shared::companion::fed`): what eating gives a player lies on it
//! with its spells (`MobSpells`), its healing restoring Health over time as
//! a player's does (`fed_restore`, added to `Mob::limits`), its other
//! effects counting in its attributes. A potion is drunk as a mob drinks
//! one in a fight (`choice/drink`), by the same cooldowns.
//!
//! Claude's choice: moving and being hurt don't end a companion's eating
//! healing (it follows its owner, so moving would end it at once).

use shared::bonus::{Effect, Source, Totals};
use shared::brewing::{Combination, drunk};
use shared::companion::CompanionRefusal;
use shared::durability::{Condition, freshened};
use shared::grimoire::Role;
use shared::item::Quality;
use shared::potion::Contents;
use shared::vitals::{Limits, Points, Vital};

use super::super::Mob;

/// Whether an effect from `source` is eating's: healing or a food's effects.
pub(in crate::entities) fn feeds(source: Source) -> bool {
    source.is_eaten()
        || matches!(
            source,
            Source::FruitEffects(_)
                | Source::VegetableEffects(_)
                | Source::FungusEffects(_)
                | Source::WellFed
        )
}

/// Adds to `limits` what eating restores, until the first such effect ends.
pub(in crate::entities) fn fed_restore(limits: &mut Limits, effects: &[Effect]) {
    let fed: Vec<&Effect> = (effects.iter()).filter(|e| feeds(e.source)).collect();
    let totals = Totals::of(fed.iter().flat_map(|e| &e.bonuses));
    let (health, mana) = (
        totals.restoring(Vital::Health),
        totals.restoring(Vital::Mana),
    );
    if health == 0 && mana == 0 {
        return;
    }
    limits.restore.health += health;
    limits.restore.mana += mana;
    let until = fed.iter().filter_map(|e| e.end).min();
    limits.restore.until = match (limits.restore.until, until) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
}

impl Mob {
    /// A hireling's spellbook after learning a scroll, and the roles it can
    /// now cast: its kit follows (`Kit::with_spells`).
    pub(crate) fn learnt(&mut self, book: shared::spell::Spellbook, roles: Vec<Role>) {
        if let Some(tie) = self.companion.as_mut() {
            tie.spellbook = Some(book);
            tie.kit = tie.kit.with_spells(roles);
        }
    }

    /// Lays what eating gave it at `tick`, each in place of an earlier one
    /// it replaces (the latest food counts, as a player's).
    pub(crate) fn eat_given(&mut self, effects: Vec<Effect>, tick: u64) {
        self.vitals.settle(self.limits(), tick);
        for effect in effects {
            self.spells.lay(effect);
        }
        self.refresh_spells(tick);
    }

    /// Drinks a potion of `contents` given to it at `tick`: Health and Mana
    /// at once, its attributes as effects; refused while still cooling down
    /// from one like it.
    pub(crate) fn drink_given(
        &mut self,
        contents: &Contents,
        (quality, condition): (Quality, Condition),
        tick: u64,
    ) -> Result<(), CompanionRefusal> {
        let combination = Combination::of(contents);
        if !self.fight.drink.cooldowns.ready(combination, tick) {
            return Err(CompanionRefusal::StillCooling);
        }
        let done = drunk(contents, quality, tick);
        for effect in freshened(done.effects, condition) {
            self.spells.lay(effect);
        }
        let limits = self.limits();
        for (vital, amount) in done.vitals {
            if amount > 0 {
                (self.vitals).restore(vital, Points(amount.unsigned_abs()), limits, tick);
            }
        }
        self.refresh_spells(tick);
        self.fight.drink.cooldowns.drank(combination, tick);
        Ok(())
    }
    /// Health eating gives back a second, in thousandths (for tests).
    #[cfg(test)]
    pub(crate) fn fed_health(&self) -> u32 {
        let mut limits = Limits::default();
        fed_restore(&mut limits, self.spells.effects());
        limits.restore.health
    }
}
