//! A player's things worn by fighting (durability plan PR 3): the weapon that
//! struck by the hardest thing it met, the armour a blow met by what each piece
//! took off, and the shield or the weapon that kept some of it off. What strikes
//! keeps the remainder of each blow's wear (`WearOwed`). The server calls
//! these; mobs' gear doesn't wear.

use super::{WearOwed, Wears, armour_wear, blow_wear, rules, shield_wear};
use crate::combat::{DamageType, Met, Shot, Struck, Weapon};
use crate::id::Id;
use crate::item::Inventory;
use crate::item_form::ItemForm;

/// What struck: how hard it is (steel 100), how much faster it bites into
/// armour per mille (`combat::WeaponWear::armour`), and how it harmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Striking {
    pub hardness: u16,
    pub bite: u16,
    pub damage: DamageType,
}

impl Striking {
    /// A blow by `weapon` that struck as `struck` says (by its main type when
    /// it landed nowhere).
    pub fn blow(weapon: &Weapon, struck: Option<Struck>) -> Self {
        Self {
            hardness: weapon.wear.hardness,
            bite: weapon.wear.armour,
            damage: struck.map_or(weapon.split.main(), |struck| struck.damage),
        }
    }

    /// A shot or throw that struck as `struck` says.
    pub fn shot(shot: &Shot, struck: Option<Struck>) -> Self {
        Self {
            hardness: shot.hardness,
            bite: 1000,
            damage: struck.map_or(shot.split.main(), |struck| struck.damage),
        }
    }
}

impl Inventory {
    /// The carried item `id` (a weapon, a shield bashing, a boot kicking)
    /// struck and met `met`: worn by the hardest thing it met, what is less
    /// than a whole hundredth kept in `owed`. Whether it changed.
    pub fn wear_striker(&mut self, owed: &mut WearOwed, id: Id, met: &Met) -> bool {
        let Some(rule) = self.find(id).and_then(|item| rules(item).wear) else {
            return false;
        };
        owed.wear(self, id, blow_wear(rule, met.hardest)).changed
    }

    /// Struck by `by`, meeting `met`: each worn piece by what it took off, and
    /// the shield by what it kept off; with no shield in it, the main hand's
    /// weapon `parried` (its id) as a blow on it, its remainder kept in `owed`.
    /// Whether anything changed.
    pub fn wear_struck(
        &mut self,
        owed: &mut WearOwed,
        met: &Met,
        by: Striking,
        parried: Option<Id>,
    ) -> bool {
        let mut changed = false;
        for piece in met.pieces() {
            let Some(rule) = self.find(piece.item).and_then(|item| rules(item).wear) else {
                continue;
            };
            let wear = armour_wear(rule, piece.taken, by.hardness, by.bite);
            changed |= self.wear_down(piece.item, wear);
        }
        match met.shield {
            Some(shield) => changed |= self.wear_shield(shield, met.blocked, by),
            None => {
                if let Some(weapon) = parried {
                    changed |= self.wear_striker(owed, weapon, &Met::FLESH.meeting(by.hardness));
                }
            }
        }
        changed
    }

    /// The shield `id` kept `blocked` off a blow by `by`. Whether it changed.
    fn wear_shield(&mut self, id: Id, blocked: u64, by: Striking) -> bool {
        let Some(item) = self.find(id) else {
            return false;
        };
        let (Some(rule), Some(ItemForm::Shield(form))) = (rules(item).wear, &item.form) else {
            return false;
        };
        if rule.wears != Wears::Shield || blocked == 0 {
            return false;
        }
        let wear = shield_wear(rule, form, (blocked, by.damage), by.hardness);
        self.wear_down(id, wear)
    }

    /// The boots or shoes on its feet, if any wear: what a kick strikes with.
    pub fn kicking_with(&self) -> Option<Id> {
        (self.worn.iter())
            .find(|item| super::wears(item.kind) == Some(Wears::Footwear))
            .map(|item| item.id)
    }
}
