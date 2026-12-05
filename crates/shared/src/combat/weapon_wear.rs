//! `WeaponWear`: what a weapon's condition does to its blows, and what it does
//! to what it meets (durability plan PR 3): how hard it is, how well it works
//! now, and how hard a blunt head bites into armour.

use crate::blunt::{Back, BluntForm, Face, Head};
use crate::durability::{SOFT, hardness};
use crate::item::Item;
use crate::material::Material;

/// How a weapon wears and is worn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponWear {
    /// Its striking part's hardness (steel 100): what it wears armour and
    /// shields by. Flesh for bare hands.
    pub hardness: u16,
    /// How well it works at its condition, per mille
    /// (`durability::effectiveness`): its blows' harm times it, none broken.
    pub working: u16,
    /// How much faster it wears armour, per mille: flanges, split faces and
    /// beaks bite into it (owner).
    pub armour: u16,
}

impl WeaponWear {
    /// Bare hands: soft, always working, wearing armour as usual.
    pub const BARE: Self = Self::flesh(SOFT);

    /// A body's own weapon as hard as this: never worn, always working.
    pub const fn flesh(hardness: u16) -> Self {
        Self {
            hardness,
            working: 1000,
            armour: 1000,
        }
    }

    /// An item striking with `material`, working by its condition.
    pub fn of(item: &Item, material: Material) -> Self {
        Self {
            hardness: hardness(material),
            working: item.condition.effectiveness() / 10,
            armour: 1000,
        }
    }

    /// A blunt weapon: by its head's material, flanged heads, split faces and
    /// beaks wearing armour faster.
    pub fn of_blunt(item: &Item, blunt: &BluntForm) -> Self {
        Self {
            armour: head_bite(blunt),
            ..Self::of(item, blunt.head_material)
        }
    }
}

/// Flanges and beaks: half again; split faces: 30% more (first guesses).
pub const FLANGE_BITE: u16 = 1500;
pub const SPLIT_FACE_BITE: u16 = 1300;
pub const BEAK_BITE: u16 = 1500;

/// How much faster a blunt head wears armour, per mille.
pub fn head_bite(blunt: &BluntForm) -> u16 {
    let head = match blunt.head_kind {
        Head::Flanged => FLANGE_BITE,
        Head::Face if blunt.face == Face::Split => SPLIT_FACE_BITE,
        _ => 1000,
    };
    let back = match blunt.back {
        Back::Beak | Back::Pick => BEAK_BITE,
        _ => 1000,
    };
    head.max(back)
}
