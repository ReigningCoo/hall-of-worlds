//! Everything about a mob that comes from what it wears and holds, worked out
//! from its gear (mob combat abilities plan PR 1): once when it is made
//! (`made.rs`), and again whenever its gear changes (`Mob::regear`), such as
//! an archer drawing its sidearm (`archer::swap`). Clients see the new look
//! through the usual mob sync, which tells a changed `worn`.

use shared::combat::Wielded;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::item::Inventory;
use shared::mob::scent_strength;
use shared::sheet::{Attributes, Sheet};
use shared::wear::WornLook;

use super::Mob;
use super::archer::Archery;

/// What a mob's gear makes of it.
pub(super) struct Geared {
    pub wielded: Wielded,
    pub worn: Vec<shared::item::Item>,
    pub shown: Vec<WornLook>,
    pub scent: u32,
    pub bonuses: shared::bonus::Totals,
    /// Its rolled attributes with what it wears'.
    pub attributes: Attributes,
    /// Its speed carrying all this, before spells.
    pub own_speed: u32,
    pub archery: Option<Archery>,
}

impl Geared {
    /// What `carrying` makes of a `kind` of `gender` rolled with `rolled`.
    pub(super) fn of(
        kind: CreatureKind,
        gender: Gender,
        rolled: &Attributes,
        carrying: &Inventory,
    ) -> Self {
        let sheet = Sheet {
            attributes: *rolled,
            gender,
            ..Sheet::new(kind)
        };
        let bonuses = sheet.totals(&carrying.worn, 0);
        Self {
            wielded: Wielded::of(carrying),
            worn: carrying.worn.clone(),
            shown: carrying.shown(),
            scent: scent_strength(carrying),
            attributes: bonuses.attributes(rolled),
            bonuses,
            own_speed: sheet.speed(carrying),
            archery: Archery::of(carrying),
        }
    }
}

impl Mob {
    /// Works out again all that comes from what it wears and holds, now
    /// `carrying` (its `MobRecord::gear`), at `tick`: its speed under spells
    /// too, and its Health and Mana keeping their share of a new most.
    pub(super) fn regear(&mut self, carrying: &Inventory, tick: u64) {
        let before = self.limits();
        let geared = Geared::of(self.kind, self.gender, &self.rolled, carrying);
        self.wielded = geared.wielded;
        self.worn = geared.worn;
        self.shown = geared.shown;
        self.scent = geared.scent;
        self.bonuses = geared.bonuses;
        self.attributes = geared.attributes;
        self.own_speed = geared.own_speed;
        self.archery = geared.archery;
        self.fight.drink.potions = super::choice::potions_of(carrying);
        self.repace(tick);
        let after = self.limits();
        self.vitals.rebase(before, after, tick);
    }
}

#[cfg(test)]
mod tests;
