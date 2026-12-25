//! `Weapon`: what combat needs to know of what a creature attacks with.

use crate::creature::CreatureKind;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::noise::Loudness;
use crate::skill::{SkillId, key_of};

use super::reach::MM_PER_UNIT;
use super::{DamageType, Natural, Split, WeaponType, WeaponWear};

/// What an attack is made with, as far as the rules care: bare hands (or claws,
/// hooves, beaks: whatever a kind fights with), a blade or a blunt weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weapon {
    /// The type of weapon (a family of blade or of blunt weapon), or `None`
    /// for no weapon.
    pub family: Option<WeaponType>,
    /// What it weighs, in grams.
    pub grams: u32,
    /// From the end of the handle to the tip, in millimetres, at its size: an
    /// axe's haft alone, as its edge runs down beside it (`BladeForm::length`).
    pub length_mm: u32,
    pub quality: Quality,
    /// How fine its metal is (`Material::tier`, 1 to 4).
    pub metal_tier: u64,
    /// A pattern-welded weapon's own strength, per mille in place of its
    /// metal's (`smithing::Pattern::strength`, smithing plan PR 7).
    pub pattern: Option<u64>,
    /// Its own skill node (`combat/melee/<type>/<weapon>`), when the tree has one
    /// by its name.
    pub skill: Option<SkillId>,
    /// How its blows cut, stab or strike blunt (`Split::of` its blade,
    /// `Split::of_blunt` a blunt weapon).
    pub split: Split,
    /// The way it strikes with the body, for no blade (`Weapon::natural`):
    /// `None` is a plain fist.
    pub natural: Option<Natural>,
    /// How far its blows are heard (`noise::Noise::blow`): blunt weapons by
    /// their make (`BluntForm::loudness`), blades and bare hands Ordinary.
    pub loudness: Loudness,
    /// How a part kept out of sight harms, if it has one (`BluntForm::hidden`,
    /// blunt weapons plan PR 9): never in `split`, only by aim (`hidden.rs`).
    pub hidden: Option<DamageType>,
    /// Its condition's effect on its blows, and how it wears what it meets
    /// (durability plan PR 3).
    pub wear: WeaponWear,
}

impl Weapon {
    /// Fighting with no weapon.
    pub const UNARMED: Self = Self {
        family: None,
        grams: 0,
        length_mm: 0,
        quality: Quality::Common,
        metal_tier: 2,
        pattern: None,
        skill: None,
        split: Split::BLUNT,
        natural: None,
        loudness: Loudness::Ordinary,
        hidden: None,
        wear: WeaponWear::BARE,
    };

    /// The weapon an item is, if it is one: a blade or a blunt weapon, which
    /// know their own weight and length. Knuckledusters too, which punch by
    /// the Unarmed skill (`is_unarmed`) but are not bare hands (`is_bare`).
    pub fn of(item: &Item) -> Option<Self> {
        match &item.form {
            Some(ItemForm::Blade(blade)) => {
                let family = WeaponType::Blade(blade.family);
                Some(Self {
                    family: Some(family),
                    grams: item.total_weight(),
                    length_mm: blade.length() * item.made.size.quarters() / 4,
                    quality: item.quality.unwrap_or_default(),
                    metal_tier: blade.blade_metal.tier(),
                    pattern: patterned(item, blade.blade_metal),
                    skill: own_skill(family, blade.name()),
                    split: Split::of(blade),
                    natural: None,
                    loudness: Loudness::Ordinary,
                    hidden: None,
                    wear: WeaponWear::of(item, blade.blade_metal),
                })
            }
            Some(ItemForm::Blunt(blunt)) => Self::of_blunt(item, blunt),
            _ => None,
        }
    }

    /// Whether nothing is held: bare hands, or a kind's natural weapons.
    pub fn is_bare(&self) -> bool {
        self.family.is_none()
    }

    /// Whether it is fought with by the Unarmed skill and Defence: bare hands,
    /// or a knuckleduster on the hand (blunt weapons plan PR 3).
    pub fn is_unarmed(&self) -> bool {
        self.family.is_none_or(WeaponType::is_unarmed)
    }

    /// How hard it strikes unarmed, per mille of a fist (`Natural::harm`).
    pub fn natural_harm(&self) -> u64 {
        self.natural.map_or(1000, Natural::harm)
    }

    /// How heavy it feels to swing: its weight, counted for more the longer it
    /// is, as weight far from the hands is slower to move (polearms are slow by
    /// leverage more than by grams). A metre long counts as it weighs. First guess.
    pub fn handling_grams(&self) -> u32 {
        let per_mille = (667 + self.length_mm / 3).max(500);
        (u64::from(self.grams) * u64::from(per_mille) / 1000) as u32
    }

    /// How much further it reaches than the arm holding it, in units (240 a
    /// cell): its length (`MM_PER_UNIT`), so spears and polearms reach
    /// furthest and a dagger has to get close; nothing for bare hands.
    pub fn reach(&self) -> u64 {
        u64::from(self.length_mm / MM_PER_UNIT)
    }

    /// Whether it is a blade, cutting or stabbing along its edge or point.
    pub fn is_edged(&self) -> bool {
        self.family.is_some_and(WeaponType::is_blade)
    }

    /// Whether it swings round a shield's block: flails and three-section
    /// staves (the Flail family), for a quarter of the shield's Defence lost
    /// and a slower recovery (`block.rs`, owner 2026-12-01).
    pub fn rounds_shields(&self) -> bool {
        self.family == Some(WeaponType::Blunt(crate::blunt::Family::Flail))
    }

    /// The skill attacking with it practises and is checked by: its own node or
    /// its type's, or fighting unarmed as this kind of creature.
    pub fn attack_skill(&self, kind: CreatureKind) -> Option<SkillId> {
        match self.family {
            Some(family) if !family.is_unarmed() => self
                .skill
                .or_else(|| SkillId::find(&format!("combat/melee/{}", family.key()))),
            _ => {
                let kind = key_of(kind.def().name);
                SkillId::find(&format!("combat/melee/unarmed/{kind}"))
            }
        }
    }

    /// The skill defending with it in hand practises and is checked by
    /// (`combat/melee/defence/<type>`, or unarmed).
    pub fn defence_skill(&self) -> Option<SkillId> {
        let kind = self.family.map_or("unarmed", WeaponType::key);
        SkillId::find(&format!("combat/melee/defence/{kind}"))
    }
}

/// A weapon's own skill node by its name (`combat/melee/<type>/<weapon>`), if
/// the tree has one.
pub(super) fn own_skill(family: WeaponType, name: &str) -> Option<SkillId> {
    SkillId::find(&format!("combat/melee/{}/{}", family.key(), key_of(name)))
}

/// A pattern-welded item's strength per mille, its own metal `metal`.
pub(super) fn patterned(item: &Item, metal: crate::material::Material) -> Option<u64> {
    (item.pattern).map(|pattern| u64::from(pattern.strength(metal)))
}
