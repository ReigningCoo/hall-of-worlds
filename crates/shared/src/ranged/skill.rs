//! Which skill a ranged weapon is shot or thrown by, and which blades and
//! blunt weapons are made to be thrown.

use super::{Design, Family, Profile, RangedForm};
use crate::blade::BladeForm;
use crate::blunt::BluntForm;
use crate::skill::SkillId;

/// A bow this long or longer is a longbow to the skill tree.
const LONGBOW_FROM_MM: u16 = 1600;
/// A crossbow drawing more than this is a heavy one to the skill tree.
const HEAVY_CROSSBOW_ABOVE_KGF: u16 = 110;

impl RangedForm {
    /// Its node in the skill tree, as a path under `combat/ranged`.
    pub fn skill_path(&self) -> &'static str {
        match self.family() {
            Family::Bow => {
                let curved = matches!(self.profile, Some(Profile::Recurve | Profile::Reflex));
                match () {
                    _ if curved => "combat/ranged/bow/recurve",
                    _ if self.length >= LONGBOW_FROM_MM => "combat/ranged/bow/longbow",
                    _ => "combat/ranged/bow/shortbow",
                }
            }
            Family::Crossbow if self.draw > HEAVY_CROSSBOW_ABOVE_KGF => {
                "combat/ranged/crossbow/heavy"
            }
            Family::Crossbow => "combat/ranged/crossbow/light",
            Family::Sling if self.design == Design::StaffSling => "combat/ranged/sling/staff",
            Family::Sling => "combat/ranged/sling/sling",
            Family::Dart => "combat/ranged/thrown/dart",
            Family::Club => "combat/ranged/thrown/club",
            Family::Boomerang => "combat/ranged/thrown/boomerang",
            Family::Bolas | Family::Net | Family::Lasso => "combat/ranged/thrown/entangling",
            Family::Blowgun => "combat/ranged/blowgun",
            Family::SpearThrower => "combat/ranged/thrown/spearthrower",
        }
    }

    /// Its node in the skill tree.
    pub fn skill(&self) -> Option<SkillId> {
        SkillId::find(self.skill_path())
    }
}

/// The thrown skill a blade is made to be thrown by, if it is: javelins,
/// pila, angons, harpoons and assegais, throwing knives, throwing axes,
/// franciscas and tomahawks (as built, Claude's: these stay blades).
pub fn thrown_blade(blade: &BladeForm) -> Option<&'static str> {
    Some(match blade.name() {
        "Throwing Knife" => "combat/ranged/thrown/knife",
        "Throwing Axe" | "Francisca" | "Tomahawk" => "combat/ranged/thrown/axe",
        "Javelin" | "Pilum" | "Angon" | "Harpoon" | "Assegai" => "combat/ranged/thrown/javelin",
        _ => return None,
    })
}

/// The thrown skill a blunt weapon is made to be thrown by, if it is (blunt
/// weapons plan PR 4, owner 2026-12-01: one item, swung with Attack and
/// thrown with Ranged Attack): the knobkerrie, rungu, waddy and throwing club
/// by the club skill, as when they were ranged weapons; the aklys on its strap
/// too; the rope dart, on its cord, as a dart.
pub fn thrown_blunt(blunt: &BluntForm) -> Option<&'static str> {
    Some(match blunt.name() {
        "Knobkerrie" | "Rungu" | "Waddy" | "Throwing Club" | "Aklys" => "combat/ranged/thrown/club",
        "Rope Dart" => "combat/ranged/thrown/dart",
        _ => return None,
    })
}
