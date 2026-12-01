//! `Weapon::of_blunt`: what combat needs of a blunt weapon (blunt weapons plan
//! PR 2), and how far it reaches by its build.

use crate::blunt::{BluntForm, Build};
use crate::item::Item;

use super::weapon::own_skill;
use super::{Split, Weapon, WeaponType};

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
        Some(Self {
            family: Some(family),
            grams: item.total_weight(),
            length_mm: length.min(LASH_MOST_MM),
            quality: item.quality.unwrap_or_default(),
            metal_tier: blunt.head_material.tier(),
            skill: (!family.is_unarmed())
                .then(|| own_skill(family, blunt.name()))
                .flatten(),
            split: Split::of_blunt(blunt),
            natural: None,
            loudness: blunt.loudness(),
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
