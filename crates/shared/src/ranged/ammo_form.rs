//! `AmmoForm`: one stack of ammunition as made (ranged weapons plan PR 2): what
//! it is, its head, its shaft's wood and whether it is damaged. Counted items
//! stack by kind and form, so by make.

use serde::{Deserialize, Serialize};

use super::{Ammo, Head};
use crate::item::{Item, Shape};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::rng::Rng;

/// How well a broken arrow or deformed bullet still shoots, per cent of a
/// whole one's accuracy and harm (owner: "much worse"; first guesses for the
/// shooting rules, PR 4).
pub const DAMAGED_ACCURACY_PERCENT: u32 = 40;
pub const DAMAGED_HARM_PERCENT: u32 = 50;

/// Woods arrow shafts are made of, by weight (research: ash, poplar, beech,
/// hazel, birch, cedar; bamboo and reed).
const ARROW_SHAFTS: &[(Material, u64)] = &[
    (Material::Ash, 4),
    (Material::Birch, 3),
    (Material::Pine, 2),
    (Material::Hazel, 2),
    (Material::Cedar, 2),
    (Material::Beech, 1),
    (Material::Bamboo, 2),
];
/// Bolts' shafts: short, stout hardwood.
const BOLT_SHAFTS: &[(Material, u64)] =
    &[(Material::Ash, 3), (Material::Beech, 2), (Material::Oak, 1)];
/// Spear-thrower darts': long, light and straight.
const DART_SHAFTS: &[(Material, u64)] = &[
    (Material::Hazel, 3),
    (Material::Willow, 2),
    (Material::Cedar, 1),
    (Material::Bamboo, 1),
];

/// What a stack of ammunition is, but for its shaft: what Give Item asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AmmoMake {
    pub ammo: Ammo,
    /// An arrow's or bolt's head.
    pub head: Option<Head>,
    /// A broken arrow, bolt or dart, or a deformed bullet: still shot, much
    /// worse.
    pub damaged: bool,
}

/// One stack of ammunition's make.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AmmoForm {
    pub make: AmmoMake,
    /// The shaft's wood, for arrows, bolts and spear-thrower darts.
    pub shaft: Option<Material>,
}

impl AmmoMake {
    /// Its name: "Bodkin Arrow", "Broken Bolt", "Deformed Lead Bullet".
    pub fn name(&self) -> String {
        let mut name = String::new();
        if let Some(word) = self.ammo.damaged_word().filter(|_| self.damaged) {
            name.push_str(word);
            name.push(' ');
        }
        if let Some(head) = self.head {
            name.push_str(head.name());
            name.push(' ');
        }
        name.push_str(self.ammo.name());
        name
    }

    /// Every make there is of this ammunition, whole ones first: Give
    /// Item's choices.
    pub fn every(ammo: Ammo) -> Vec<Self> {
        let heads: Vec<Option<Head>> = match ammo.has_head() {
            true => Head::of(ammo).iter().map(|&(head, _)| Some(head)).collect(),
            false => vec![None],
        };
        let damaged: &[bool] = match ammo.damaged_word() {
            Some(_) => &[false, true],
            None => &[false],
        };
        (damaged.iter())
            .flat_map(|&damaged| {
                (heads.iter()).map(move |&head| Self {
                    ammo,
                    head,
                    damaged,
                })
            })
            .collect()
    }
}

impl AmmoForm {
    pub fn name(&self) -> String {
        self.make.name()
    }

    /// The cells one takes (`Ammo::shape`).
    pub fn shape(&self) -> Shape {
        self.make.ammo.shape(self.make.damaged)
    }

    /// What one weighs: its kind's, with its head's extra; a broken shaft
    /// lost half its length (a deformed bullet weighs what it did).
    pub fn grams(&self) -> u32 {
        let whole = self.make.ammo.grams() + self.make.head.map_or(0, Head::extra_grams);
        match (self.make.damaged, self.make.ammo) {
            (true, Ammo::LeadBullet) | (false, _) => whole,
            (true, _) => whole.div_ceil(2),
        }
    }

    /// What it is mostly made of, for its value: its shaft, or lead; none
    /// for stones and clay, which are worth their weight as raw goods.
    pub fn material(&self) -> Option<Material> {
        match self.make.ammo {
            Ammo::LeadBullet => Some(Material::Lead),
            _ => self.shaft,
        }
    }

    /// How accurately it shoots, per cent of a whole one's.
    pub fn accuracy_percent(&self) -> u32 {
        match self.make.damaged {
            true => DAMAGED_ACCURACY_PERCENT,
            false => 100,
        }
    }

    /// How much it harms, per cent of a whole one's.
    pub fn harm_percent(&self) -> u32 {
        match self.make.damaged {
            true => DAMAGED_HARM_PERCENT,
            false => 100,
        }
    }

    /// This one broken (or deformed), for the shooting rules (PR 4): `None`
    /// if it can't be (stones, clay), or already is.
    pub fn damage(&self) -> Option<Self> {
        (self.make.ammo.damaged_word().is_some() && !self.make.damaged).then_some(Self {
            make: AmmoMake {
                damaged: true,
                ..self.make
            },
            ..*self
        })
    }
}

/// A stack of ammunition of `kind`'s sort: its make as asked if it is one of
/// the kind's, else rolled whole, then its shaft's wood (`shaft` if asked and
/// shafts may be of it). `None` if the kind is no ammunition or the asking
/// can't be met. Every roll is made whatever is asked, so asking leaves the
/// others as they were.
pub fn roll_ammo(
    rng: &mut Rng,
    kind: crate::item::ItemKind,
    make: Option<AmmoMake>,
    shaft: Option<Material>,
) -> Option<AmmoForm> {
    let ammos = Ammo::of_kind(kind);
    if ammos.is_empty() {
        return None;
    }
    let ammo = rng.pick_weighted(ammos);
    let heads = Head::of(ammo);
    let head = (!heads.is_empty()).then(|| rng.pick_weighted(heads));
    let mut rolled = AmmoMake {
        ammo,
        head,
        damaged: false,
    };
    if let Some(make) = make {
        if make.ammo.kind() != kind || !AmmoMake::every(make.ammo).contains(&make) {
            return None;
        }
        rolled = make;
    }
    let shafts = shafts(rolled.ammo);
    let rolled_shaft = (!shafts.is_empty()).then(|| rng.pick_weighted(shafts));
    let shaft = match shaft {
        Some(wanted) if shafts.iter().any(|&(wood, _)| wood == wanted) => Some(wanted),
        Some(_) => return None,
        None => rolled_shaft,
    };
    Some(AmmoForm {
        make: rolled,
        shaft,
    })
}

/// The woods this ammunition's shaft may be, by weight; none if its shaft
/// isn't chosen.
pub fn shafts(ammo: Ammo) -> &'static [(Material, u64)] {
    match ammo {
        Ammo::Arrow => ARROW_SHAFTS,
        Ammo::Bolt => BOLT_SHAFTS,
        Ammo::SpearThrowerDart => DART_SHAFTS,
        _ => &[],
    }
}

impl Item {
    /// Its ammunition's make, if it is ammunition.
    pub fn ammo(&self) -> Option<&AmmoForm> {
        match &self.form {
            Some(ItemForm::Ammo(ammo)) => Some(ammo),
            _ => None,
        }
    }
}
