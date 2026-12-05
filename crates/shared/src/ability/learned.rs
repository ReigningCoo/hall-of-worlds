//! `Learned`: the abilities one character has learned, rather than knowing them
//! by its body or from a skill. Saved on its sheet (`Sheet::abilities`).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::Ability;
use crate::item::Inventory;

/// The abilities a character has learned, kept for good: none in a save from
/// before learning. Saved as a list of names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Learned(BTreeSet<Ability>);

impl Learned {
    /// Whether it has learned this.
    pub fn knows(&self, ability: Ability) -> bool {
        self.0.contains(&ability)
    }

    /// Learns it: `true` if it is new.
    pub fn learn(&mut self, ability: Ability) -> bool {
        self.0.insert(ability)
    }

    /// Learns what carrying these items teaches: Collect Water on a first
    /// empty bottle (brewing plan, decision 5), Fell Tree and Cut Kindling on
    /// first holding a one-handed axe (woodcutting plan), Make Campfire on
    /// first carrying kindling (cooking plan), Ranged Attack on first holding a
    /// ranged weapon or throwing blade (ranged weapons plan), Bash on first
    /// holding a shield (shields plan PR 7), Draw Weapon on first hanging a
    /// sheath, scabbard or frog at the belt (leatherwork plan PR 2), Repair
    /// when something carried can first be repaired or cleaned with what is
    /// carried (durability plan PR 5). `true` if
    /// anything is new.
    pub fn learn_from(&mut self, carried: &Inventory) -> bool {
        let mut new = carried.empty_bottle().is_some() && self.learn(Ability::CollectWater);
        if carried.held_axe().is_some() {
            new |= self.learn(Ability::FellTree);
            new |= self.learn(Ability::CutKindling);
        }
        if carried.count_of(crate::item::ItemKind::Kindling) > 0 {
            new |= self.learn(Ability::MakeCampfire);
        }
        if carried.held_launcher().is_some() {
            new |= self.learn(Ability::RangedAttack);
        }
        if carried.held_shield().is_some() {
            new |= self.learn(Ability::Bash);
        }
        if carried.carries_furniture() {
            new |= self.learn(Ability::Place);
        }
        if carried.tied_in(true).next().is_some() {
            new |= self.learn(Ability::DrawWeapon);
        }
        if crate::durability::can_repair_carried(carried) {
            new |= self.learn(Ability::Repair);
        }
        new
    }

    /// Every ability learned, in the enum's order.
    pub fn iter(&self) -> impl Iterator<Item = Ability> + '_ {
        self.0.iter().copied()
    }
}
