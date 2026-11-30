//! What a creature shoots or throws with (ranged weapons plan PR 4): a ranged
//! weapon held, or a blade made to be thrown (`thrown_blade`). Ranged Attack
//! is learned on first holding one, and works with whichever is held.

use super::{Family, RangedForm, thrown_blade};
use crate::blade::BladeForm;
use crate::creature::Location;
use crate::item::{Inventory, Item, Quality};
use crate::item_form::ItemForm;
use crate::skill::SkillId;

/// A held thing Ranged Attack shoots or throws with.
#[derive(Clone, Copy, Debug)]
pub enum Launcher<'a> {
    /// A ranged weapon: a bow, a sling, a dart thrown itself.
    Ranged(&'a RangedForm),
    /// A javelin, throwing knife or throwing axe: thrown itself.
    Blade(&'a BladeForm),
}

/// A held item Ranged Attack can use, with what it is.
#[derive(Clone, Copy, Debug)]
pub struct HeldLauncher<'a> {
    pub item: &'a Item,
    pub launcher: Launcher<'a>,
}

impl<'a> HeldLauncher<'a> {
    /// `item` as something to shoot or throw with, if it is one.
    pub fn of(item: &'a Item) -> Option<Self> {
        let launcher = match &item.form {
            Some(ItemForm::Ranged(form)) => Launcher::Ranged(form),
            Some(ItemForm::Blade(blade)) if thrown_blade(blade).is_some() => Launcher::Blade(blade),
            _ => return None,
        };
        Some(Self { item, launcher })
    }

    /// The ranged weapon's form, if it is one (not a thrown blade).
    pub fn ranged(&self) -> Option<&'a RangedForm> {
        match self.launcher {
            Launcher::Ranged(form) => Some(form),
            Launcher::Blade(_) => None,
        }
    }

    /// Whether it shoots ammunition (bows, crossbows, slings, blowguns,
    /// spear-throwers) rather than being thrown itself.
    pub fn shoots(&self) -> bool {
        self.ranged().is_some_and(|form| !form.ammo().is_empty())
    }

    /// The skill shooting or throwing it practises and is aimed by.
    pub fn skill(&self) -> Option<SkillId> {
        match self.launcher {
            Launcher::Ranged(form) => form.skill(),
            Launcher::Blade(blade) => thrown_blade(blade).and_then(SkillId::find),
        }
    }

    /// Its family, for timing and accuracy: a thrown blade counts as a dart.
    pub fn family(&self) -> Family {
        self.ranged().map_or(Family::Dart, RangedForm::family)
    }

    pub fn quality(&self) -> Quality {
        self.item.quality.unwrap_or_default()
    }
}

impl Inventory {
    /// The ranged weapon or throwing blade held, if any: a ranged weapon
    /// before a blade, as with a sword in one hand and a bow in the other
    /// Ranged Attack shoots the bow.
    pub fn held_launcher(&self) -> Option<HeldLauncher<'_>> {
        let held = |item: &&Item| {
            (item.kind.def().wear).is_some_and(|wear| wear.locations.contains(&Location::Held))
        };
        let mut launchers = self.worn.iter().filter(held).filter_map(HeldLauncher::of);
        let first = launchers.next()?;
        Some(match first.ranged() {
            Some(_) => first,
            None => launchers.find(|l| l.ranged().is_some()).unwrap_or(first),
        })
    }
}
