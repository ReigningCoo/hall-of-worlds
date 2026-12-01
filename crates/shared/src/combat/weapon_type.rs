//! `WeaponType`: the type of a weapon held, a family of blade or of blunt
//! weapon (blunt weapons plan PR 2), and its key in the skill tree.

use crate::{blade, blunt};

/// What type of weapon it is, which decides the skills it practises
/// (`combat/melee/<type>`) and how it is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeaponType {
    Blade(blade::Family),
    Blunt(blunt::Family),
}

impl WeaponType {
    /// Its key in the skill tree, under melee and under its Defence.
    /// Knuckledusters are fought with as Unarmed (blunt weapons plan PR 3):
    /// their own leaf is by the kind holding them (`Weapon::attack_skill`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Blade(family) => blade_key(family),
            Self::Blunt(family) => blunt_key(family),
        }
    }

    /// Whether it is a blade, cutting or stabbing along its edge or point.
    pub fn is_blade(self) -> bool {
        matches!(self, Self::Blade(_))
    }

    /// Whether it is fought with by the Unarmed skill: knuckledusters.
    pub fn is_unarmed(self) -> bool {
        self == Self::Blunt(blunt::Family::Fist)
    }
}

fn blade_key(family: blade::Family) -> &'static str {
    use blade::Family::*;
    match family {
        Knife => "knife",
        Dagger => "dagger",
        ShortSword => "shortsword",
        Sword => "sword",
        LongSword => "longsword",
        Axe => "axe",
        Spear => "spear",
        Polearm => "polearm",
    }
}

fn blunt_key(family: blunt::Family) -> &'static str {
    use blunt::Family::*;
    match family {
        Club => "club",
        Mace => "mace",
        Hammer => "hammer",
        Flail => "flail",
        Chain => "chain",
        Staff => "staff",
        Stick => "stick",
        Whip => "whip",
        Fist => "unarmed",
    }
}

impl From<blade::Family> for WeaponType {
    fn from(family: blade::Family) -> Self {
        Self::Blade(family)
    }
}

impl From<blunt::Family> for WeaponType {
    fn from(family: blunt::Family) -> Self {
        Self::Blunt(family)
    }
}
