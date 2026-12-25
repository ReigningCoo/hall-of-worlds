//! What a creature shoots or throws with (ranged weapons plan PR 4): a ranged
//! weapon held, a blade made to be thrown (`thrown_blade`), or a club made to
//! be thrown (`thrown_blunt`, blunt weapons plan PR 4). Ranged Attack
//! is learned on first holding one, and works with whichever is held.

use super::{Family, RangedForm, thrown_blade, thrown_blunt};
use crate::blade::BladeForm;
use crate::blunt::BluntForm;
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
    /// A knobkerrie, rungu, waddy or throwing club, thrown itself; an aklys
    /// or rope dart thrown on its cord and pulled back. Swung with Attack too.
    Blunt(&'a BluntForm),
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
            Some(ItemForm::Blunt(blunt)) if thrown_blunt(blunt).is_some() => Launcher::Blunt(blunt),
            _ => return None,
        };
        Some(Self { item, launcher })
    }

    /// The ranged weapon's form, if it is one (not a thrown blade or club).
    pub fn ranged(&self) -> Option<&'a RangedForm> {
        match self.launcher {
            Launcher::Ranged(form) => Some(form),
            Launcher::Blade(_) | Launcher::Blunt(_) => None,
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
            Launcher::Blunt(blunt) => thrown_blunt(blunt).and_then(SkillId::find),
        }
    }

    /// Its family, for timing and accuracy: a thrown blade counts as a dart,
    /// a thrown blunt weapon as a club.
    pub fn family(&self) -> Family {
        match self.launcher {
            Launcher::Ranged(form) => form.family(),
            Launcher::Blade(_) => Family::Dart,
            Launcher::Blunt(_) => Family::Club,
        }
    }

    /// What one thrown weighs, in grams: the top of a stack (darts in a
    /// shield's hollow), never all of it.
    pub fn thrown_grams(&self) -> u32 {
        self.item.top().own_weight()
    }

    pub fn quality(&self) -> Quality {
        self.item.quality.unwrap_or_default()
    }
}

impl Inventory {
    /// The ranged weapon or throwing blade held, if any: a ranged weapon
    /// before a blade, as with a sword in one hand and a bow in the other
    /// Ranged Attack shoots the bow. With none in hand, a dart in a held
    /// shield's hollow (shields plan PR 4: `shield::ShieldForm::hollow`).
    pub fn held_launcher(&self) -> Option<HeldLauncher<'_>> {
        let held = |item: &&Item| item.is_held();
        let mut launchers = self.worn.iter().filter(held).filter_map(HeldLauncher::of);
        let Some(first) = launchers.next() else {
            return self.hollow_dart();
        };
        Some(match first.ranged() {
            Some(_) => first,
            None => launchers.find(|l| l.ranged().is_some()).unwrap_or(first),
        })
    }

    /// A dart in a held shield's hollow, to throw: the smallest stack, so
    /// stacks are used up.
    fn hollow_dart(&self) -> Option<HeldLauncher<'_>> {
        let shields = self.worn.iter().filter(|item| {
            // Not one slung on the back: out of reach (shields plan PR 6).
            matches!(item.form, Some(ItemForm::Shield(_)))
                && item.is_held()
                && item.container().is_some()
        });
        shields
            .flat_map(|shield| shield.contents.iter().map(|placed| &placed.item))
            .filter(|stack| !stack.holds_quest_item())
            .filter_map(HeldLauncher::of)
            .min_by_key(|launcher| launcher.item.count())
    }
}
