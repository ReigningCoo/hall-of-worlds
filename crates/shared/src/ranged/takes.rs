//! Which ammunition each ranged weapon shoots, and the stack a shot is taken
//! from: a tied holder's first (quick), else anything carried (slow,
//! `reload.rs`).

use serde::{Deserialize, Serialize};

use super::{Ammo, Design, Family, RangedForm};
use crate::id::Id;
use crate::item::{Inventory, Item};

/// Where a shot's ammunition comes from, which sets how long reloading
/// takes (`reload_ms`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmmoFrom {
    /// A holder tied to the belt (quiver, bolt case, shot pouch): quick.
    Belt,
    /// The own grid or a bag: much slower (owner, 2026-11-29).
    Pack,
}

impl Family {
    /// The ammunition a family shoots; none for what is thrown itself.
    pub const fn ammo(self) -> &'static [Ammo] {
        match self {
            Self::Bow => &[Ammo::Arrow],
            Self::Crossbow => &[Ammo::Bolt],
            Self::Sling => &[Ammo::SlingStone, Ammo::ClayShot, Ammo::LeadBullet],
            Self::Blowgun => &[Ammo::BlowgunDart, Ammo::ClayPellet],
            Self::SpearThrower => &[Ammo::SpearThrowerDart],
            _ => &[],
        }
    }
}

impl RangedForm {
    /// The ammunition this weapon shoots: its family's, but a bullet
    /// crossbow's balls of stone, clay or lead.
    pub fn ammo(&self) -> &'static [Ammo] {
        match self.design {
            Design::BulletCrossbow => &[
                Ammo::SlingStone,
                Ammo::ClayShot,
                Ammo::LeadBullet,
                Ammo::ClayPellet,
            ],
            _ => self.family().ammo(),
        }
    }

    /// Whether it shoots this item (by its top, if a stack).
    pub fn takes(&self, item: &Item) -> bool {
        item.top()
            .ammo()
            .is_some_and(|form| self.ammo().contains(&form.make.ammo))
    }
}

/// The stack `weapon`'s next shot comes from, and from where: a tied holder's
/// stack if any holds what it shoots, else one in the own grid or a bag.
/// Whole ammunition before damaged, then the smallest stack, so stacks are
/// used up. Never a quest item.
pub fn ammo_to_use(inventory: &Inventory, weapon: &RangedForm) -> Option<(Id, AmmoFrom)> {
    let best = |stacks: &mut dyn Iterator<Item = &Item>| {
        stacks
            .filter(|stack| weapon.takes(stack) && !stack.holds_quest_item())
            .min_by_key(|stack| {
                let damaged = stack.top().ammo().is_some_and(|form| form.make.damaged);
                (damaged, stack.count())
            })
            .map(|stack| stack.id)
    };
    let holders: Vec<&Item> = inventory
        .bag_slots
        .iter()
        .filter(|bag| is_holder(bag))
        .collect();
    let mut on_belt = holders
        .iter()
        .flat_map(|holder| holder.contents.iter().map(|p| &p.item));
    if let Some(id) = best(&mut on_belt) {
        return Some((id, AmmoFrom::Belt));
    }
    let mut carried = inventory
        .stacks_where(|_| true)
        .filter(|(stack, _)| !holders.iter().any(|holder| in_holder(holder, stack.id)))
        .map(|(stack, _)| stack);
    best(&mut carried).map(|id| (id, AmmoFrom::Pack))
}

fn is_holder(bag: &Item) -> bool {
    bag.kind.def().container.is_some_and(|inside| inside.holder)
}

fn in_holder(holder: &Item, id: Id) -> bool {
    holder.contents.iter().any(|placed| placed.item.id == id)
}
