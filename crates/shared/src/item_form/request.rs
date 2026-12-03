//! "Must be" options for rolling a new item: `RollRequest` and `Refused`, for a
//! request that can't be met; which of them each kind takes is `fields.rs`.

use serde::{Deserialize, Serialize};

use crate::armour::torso::{Links, PlateSize, Rings, ScaleShape, Weave};
use crate::armour::{Construction, Dye, Finish, Style};
use crate::cask::CaskSize;
use crate::footwear::{Build, Decoration, Fastening, Heel, Height, Toe};
use crate::item::ItemKind;
use crate::item_form::{Cut, Limits};
use crate::material::Material;
use crate::potion::LiquidKind;
use crate::ranged::AmmoMake;
use crate::vessel::VesselKind;

/// What a new item must be like. Anything left `None` is rolled as usual, so
/// `RollRequest::NONE` rolls exactly what `give_form` does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RollRequest {
    /// Armour: its style (a set's pieces share it).
    pub style: Option<Style>,
    /// Armour: its construction (a set's is its torso's).
    pub construction: Option<Construction>,
    /// Armour's or footwear's material (footwear's upper), a ring's or necklace's
    /// metal or a blade's blade metal.
    pub material: Option<Material>,
    /// Armour's finish, for pieces that have one.
    pub finish: Option<Finish>,
    /// Armour's cloth, cover and lacing, or footwear's colour.
    pub dye: Option<Dye>,
    /// A gem's material, or every stone's in a ring or necklace.
    pub gem_material: Option<Material>,
    /// A gem's cut, or every stone's in a ring or necklace (never uncut there).
    pub gem_cut: Option<Cut>,
    /// How many settings a ring or necklace has.
    pub settings: Option<u8>,
    /// What a blade must keep to; it may then be another family's kind.
    pub limits: Option<Limits>,
    /// What a bottle holds (`shared::potion`): without it, a potion if asked
    /// for effects, or else nothing.
    pub liquid: Option<LiquidKind>,
    /// How many effects a bottle's potion has: 0 for an empty bottle when no
    /// liquid is asked for.
    pub effects: Option<u8>,
    /// A cask's size (`shared::cask`).
    pub cask_size: Option<CaskSize>,
    /// Which vessel (`shared::vessel`).
    pub vessel: Option<VesselKind>,
    /// Ammunition's make (`shared::ranged`): what, its head, damaged.
    pub ammo: Option<AmmoMake>,
    /// A furniture item's design (`shared::furniture`): one of its kind's.
    #[serde(default)]
    pub furniture: Option<crate::furniture::Furniture>,
    /// A furniture item's size, long side first: one its design comes in.
    #[serde(default)]
    pub furniture_size: Option<(u8, u8)>,
    /// A smith's part's design (`shared::part`): one of its kind's.
    #[serde(default)]
    pub part: Option<crate::part::PartDesign>,
    /// Torso mail's links, weave and rings (smithing plan PR 9: the mail
    /// pliers').
    #[serde(default)]
    pub links: Option<Links>,
    #[serde(default)]
    pub weave: Option<Weave>,
    #[serde(default)]
    pub rings: Option<Rings>,
    /// Whether a torso piece of mail, ring mail, scale, plated mail or
    /// padding has sleeves.
    #[serde(default)]
    pub sleeves: Option<bool>,
    /// Torso scales' shape (the swage block's punch).
    #[serde(default)]
    pub scale_shape: Option<ScaleShape>,
    /// Torso scales' or lamellae's size (the swage block's).
    #[serde(default)]
    pub plate_size: Option<PlateSize>,
    /// Footwear's build, height, toe, heel, fastening and decoration
    /// (leatherwork plan PR 4: the leatherwork tools').
    #[serde(default)]
    pub build: Option<Build>,
    #[serde(default)]
    pub height: Option<Height>,
    #[serde(default)]
    pub toe: Option<Toe>,
    #[serde(default)]
    pub heel: Option<Heel>,
    #[serde(default)]
    pub fastening: Option<Fastening>,
    #[serde(default)]
    pub decoration: Option<Decoration>,
}

/// One of the options in a `RollRequest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Field {
    Style,
    Construction,
    Material,
    Finish,
    Dye,
    GemMaterial,
    GemCut,
    Settings,
    Limits,
    Liquid,
    Effects,
    CaskSize,
    Vessel,
    Ammo,
    Furniture,
    FurnitureSize,
    Part,
    Links,
    Weave,
    Rings,
    Sleeves,
    ScaleShape,
    PlateSize,
    Build,
    Height,
    Toe,
    Heel,
    Fastening,
    Decoration,
}

/// A request that can't be met, naming the option that couldn't be: one the kind
/// doesn't take, a value it can't have, or nothing rolled that could keep to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refused(pub Field);

impl RollRequest {
    pub const NONE: Self = Self {
        style: None,
        construction: None,
        material: None,
        finish: None,
        dye: None,
        gem_material: None,
        gem_cut: None,
        settings: None,
        limits: None,
        liquid: None,
        effects: None,
        cask_size: None,
        vessel: None,
        ammo: None,
        furniture: None,
        furniture_size: None,
        part: None,
        links: None,
        weave: None,
        rings: None,
        sleeves: None,
        scale_shape: None,
        plate_size: None,
        build: None,
        height: None,
        toe: None,
        heel: None,
        fastening: None,
        decoration: None,
    };

    /// The options it asks for.
    pub fn asked(&self) -> Vec<Field> {
        let asked = [
            (Field::Style, self.style.is_some()),
            (Field::Construction, self.construction.is_some()),
            (Field::Material, self.material.is_some()),
            (Field::Finish, self.finish.is_some()),
            (Field::Dye, self.dye.is_some()),
            (Field::GemMaterial, self.gem_material.is_some()),
            (Field::GemCut, self.gem_cut.is_some()),
            (Field::Settings, self.settings.is_some()),
            (Field::Limits, self.limits.is_some()),
            (Field::Liquid, self.liquid.is_some()),
            (Field::Effects, self.effects.is_some()),
            (Field::CaskSize, self.cask_size.is_some()),
            (Field::Vessel, self.vessel.is_some()),
            (Field::Ammo, self.ammo.is_some()),
            (Field::Furniture, self.furniture.is_some()),
            (Field::FurnitureSize, self.furniture_size.is_some()),
            (Field::Part, self.part.is_some()),
            (Field::Links, self.links.is_some()),
            (Field::Weave, self.weave.is_some()),
            (Field::Rings, self.rings.is_some()),
            (Field::Sleeves, self.sleeves.is_some()),
            (Field::ScaleShape, self.scale_shape.is_some()),
            (Field::PlateSize, self.plate_size.is_some()),
            (Field::Build, self.build.is_some()),
            (Field::Height, self.height.is_some()),
            (Field::Toe, self.toe.is_some()),
            (Field::Heel, self.heel.is_some()),
            (Field::Fastening, self.fastening.is_some()),
            (Field::Decoration, self.decoration.is_some()),
        ];
        asked
            .into_iter()
            .filter_map(|(field, asked)| asked.then_some(field))
            .collect()
    }

    /// The same, with one option rolled as usual again.
    pub fn without(mut self, field: Field) -> Self {
        match field {
            Field::Style => self.style = None,
            Field::Construction => self.construction = None,
            Field::Material => self.material = None,
            Field::Finish => self.finish = None,
            Field::Dye => self.dye = None,
            Field::GemMaterial => self.gem_material = None,
            Field::GemCut => self.gem_cut = None,
            Field::Settings => self.settings = None,
            Field::Limits => self.limits = None,
            Field::Liquid => self.liquid = None,
            Field::Effects => self.effects = None,
            Field::CaskSize => self.cask_size = None,
            Field::Vessel => self.vessel = None,
            Field::Ammo => self.ammo = None,
            Field::Furniture => self.furniture = None,
            Field::FurnitureSize => self.furniture_size = None,
            Field::Part => self.part = None,
            Field::Links => self.links = None,
            Field::Weave => self.weave = None,
            Field::Rings => self.rings = None,
            Field::Sleeves => self.sleeves = None,
            Field::ScaleShape => self.scale_shape = None,
            Field::PlateSize => self.plate_size = None,
            Field::Build => self.build = None,
            Field::Height => self.height = None,
            Field::Toe => self.toe = None,
            Field::Heel => self.heel = None,
            Field::Fastening => self.fastening = None,
            Field::Decoration => self.decoration = None,
        }
        self
    }

    /// The first option asked for that this kind doesn't take.
    pub(super) fn not_for(&self, kind: ItemKind) -> Option<Field> {
        let takes = super::fields(kind);
        self.asked()
            .into_iter()
            .find(|field| !takes.contains(field))
    }
}

/// Leaves only `wanted` its weight, if it can come up; otherwise changes nothing and
/// says so. Picking from the result draws the same numbers as from the whole list, so
/// nothing rolled after it changes.
pub(crate) fn keep_only<T: Copy + PartialEq>(options: &mut [(T, u64)], wanted: Option<T>) -> bool {
    let Some(wanted) = wanted else {
        return true;
    };
    if !options
        .iter()
        .any(|&(option, weight)| option == wanted && weight > 0)
    {
        return false;
    }
    for (option, weight) in options.iter_mut() {
        if *option != wanted {
            *weight = 0;
        }
    }
    true
}
