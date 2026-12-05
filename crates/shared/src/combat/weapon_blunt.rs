//! `Weapon::of_blunt`: what combat needs of a blunt weapon (blunt weapons plan
//! PR 2), and how far it reaches by its build.

use crate::blunt::{BluntForm, Build, Hidden};
use crate::item::Item;

use super::weapon::{own_skill, patterned};
use super::{DamageType, Split, Weapon, WeaponType, WeaponWear};

/// The most a lash or a cord counts towards reach, in millimetres: whips are
/// often used indoors, and longer would need room round the user (owner,
/// 2026-12-01, the research's "at most 3 m").
pub const LASH_MOST_MM: u32 = 3000;

impl Weapon {
    /// A blunt weapon's figures. A knuckleduster has no skill of its own: it
    /// punches by the holder's Unarmed skill (`attack_skill`).
    pub(super) fn of_blunt(item: &Item, blunt: &BluntForm) -> Option<Self> {
        let family = WeaponType::Blunt(blunt.family);
        let length = striking_length(blunt) * item.made.size.quarters() / 4;
        let split = Split::of_blunt(blunt);
        // A hidden part only brings a type nothing in sight does already.
        let hidden = hidden_type(blunt.hidden).filter(|kind| split.of_type(*kind) == 0);
        Some(Self {
            family: Some(family),
            grams: item.total_weight(),
            length_mm: length.min(LASH_MOST_MM),
            quality: item.quality.unwrap_or_default(),
            metal_tier: blunt.head_material.tier(),
            pattern: patterned(item, blunt.head_material),
            skill: (!family.is_unarmed())
                .then(|| own_skill(family, blunt.name()))
                .flatten(),
            split,
            natural: None,
            loudness: blunt.loudness(),
            hidden,
            wear: WeaponWear::of_blunt(item, blunt),
        })
    }
}

/// From the hand to the furthest it strikes, in millimetres at its ordinary
/// size: a shaft's whole length, a side head's haft, a flail's handle and
/// what swings from it, a whip's handle and lash, a cord's length.
fn striking_length(blunt: &BluntForm) -> u32 {
    let (head, handle) = (u32::from(blunt.head), u32::from(blunt.handle));
    match blunt.build {
        Build::Shaft | Build::Thickened | Build::Top | Build::Joined | Build::Lash => head + handle,
        Build::Side | Build::Cord => handle,
        Build::Hand => 0,
    }
}

/// How a hidden part harms: a spike stabs, a blade cuts. A chain hidden in a
/// staff strikes blunt as its weight already does in sight, so it brings no
/// type of its own (blunt weapons plan PR 9).
fn hidden_type(hidden: Hidden) -> Option<DamageType> {
    match hidden {
        Hidden::Spike => Some(DamageType::Stab),
        Hidden::Blade => Some(DamageType::Cut),
        Hidden::Chain | Hidden::None => None,
    }
}
