//! Hilting (smithing plan PR 7; owner: quench, then hilt, at the Fit step,
//! from wood and leather stock): a whole weapon's handle made of what Fit
//! is given. A carried plank's wood makes the grip (a sword's or knife's,
//! a whole blunt weapon's haft), leather is wrapped round it, or makes the
//! whole handle when there is no wood (a whip's lash); with neither, the
//! handle is of the weapon's own metal, as a full metal hilt. Heads for
//! Woodwork are hafted there (`part::Fitted::with_wood`), never here.

use serde::{Deserialize, Serialize};

use crate::creature::Size;
use crate::id::Id;
use crate::item::Item;
use crate::item_form::ItemForm;
use crate::material::Material;

/// What the order gives the Fit step: for a handle a carried plank and a
/// carried piece of leather, each perhaps; for plate (PR 8, `strap.rs`) the
/// leather its straps are cut from and a carried stack of rivets, both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Hilt {
    pub wood: Option<Id>,
    pub leather: Option<Id>,
    #[serde(default)]
    pub rivets: Option<Id>,
}

impl Hilt {
    /// Whether nothing is given.
    pub fn is_empty(&self) -> bool {
        self.wood.is_none() && self.leather.is_none() && self.rivets.is_none()
    }
}

/// What a handle is made of: the plank's wood and the leather's tannage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct HiltOf {
    pub wood: Option<Material>,
    pub leather: Option<Material>,
}

/// What a handle takes of each, in grams.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiltUse {
    pub wood: u32,
    pub leather: u32,
}

/// Leather wrapped round a wooden grip: a gram for every 4 mm of handle
/// (Claude's first guess: a sword's 100 mm grip 25 g), at least `LEAST_WRAP`.
pub const WRAP_MM_PER_GRAM: u32 = 4;
pub const LEAST_WRAP: u32 = 10;

/// The material a handle shows: the leather wrapped outside, else the wood,
/// else `metal`.
fn shown(hilt: HiltOf, metal: Material) -> Material {
    hilt.leather.or(hilt.wood).unwrap_or(metal)
}

/// Grams at `size`: twice as big each way, eight times as heavy.
fn at(grams: u32, size: Size) -> u32 {
    let quarters = u64::from(size.quarters());
    (u64::from(grams) * quarters * quarters * quarters / 64) as u32
}

/// Gives a whole weapon the handle `hilt` makes (`shown`); `false`, and
/// nothing changed, for anything but a blade or a blunt weapon.
pub fn hilted(item: &mut Item, hilt: HiltOf) -> bool {
    match &mut item.form {
        Some(ItemForm::Blade(blade)) => blade.handle_material = shown(hilt, blade.blade_metal),
        Some(ItemForm::Blunt(blunt)) => blunt.haft_material = shown(hilt, blunt.head_material),
        _ => return false,
    }
    true
}

/// What `hilt` takes for `item`'s handle at its size: the grip's grams in
/// the wood; the leather a wrap (`WRAP_MM_PER_GRAM`) round wood, else the
/// whole handle's grams in it; `None` for no blade or blunt weapon.
pub fn hilt_use(item: &Item, hilt: HiltOf) -> Option<HiltUse> {
    let (length, grams_of): (u16, Box<dyn Fn(Material) -> u32>) = match &item.form {
        Some(ItemForm::Blade(blade)) => {
            let blade = **blade;
            let grams = move |material| {
                let mut form = blade;
                form.handle_material = material;
                form.handle_grams()
            };
            (blade.handle, Box::new(grams))
        }
        Some(ItemForm::Blunt(blunt)) => {
            let blunt = **blunt;
            let grams = move |material| {
                let mut form = blunt;
                form.haft_material = material;
                form.haft_grams()
            };
            (blunt.handle, Box::new(grams))
        }
        _ => return None,
    };
    let size = item.made.size;
    let wood = hilt.wood.map_or(0, |wood| at(grams_of(wood), size));
    let leather = match (hilt.leather, hilt.wood) {
        (None, _) => 0,
        (Some(_), Some(_)) => {
            let wrap = (u32::from(length) / WRAP_MM_PER_GRAM).max(LEAST_WRAP);
            at(wrap, size).max(1)
        }
        (Some(leather), None) => at(grams_of(leather), size),
    };
    Some(HiltUse { wood, leather })
}

/// Why what is given for a handle can't be fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiltRefused {
    /// Wood or leather given with no Fit step in the row.
    NoFit,
    /// What is finished has no handle to fit (not a whole weapon).
    NoHandle,
    /// The wood given isn't a plank.
    NotWood,
    /// The leather given isn't leather.
    NotLeather,
    /// The plank or the leather is too small for the handle, or the straps
    /// or rivets too few for plate.
    TooLittle,
    /// Armour finished without what its Fit needs (PRs 8 and 9): plate's
    /// Straps and rivets, scales' backing and rivets, lamellae's or ring
    /// mail's leather.
    NeedsStraps,
    /// The rivets given aren't rivets.
    NotRivets,
    /// Plate's straps given aren't Strap parts (leatherwork plan PR 5).
    NotStraps,
    /// Something given that what is finished doesn't take: wood for plate,
    /// rivets for a handle, lamellar or ring mail.
    Unused,
    /// A backing its scale coat's style doesn't have (PR 9): leather for a
    /// Classical one.
    Backing,
}

/// The handle a run fits, or plate's straps and rivets, checked: what it is
/// made of and the carried stacks it takes from (worked out again for the
/// real item when the run lands, `hilt_use`, `fitting_use`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiltTaken {
    pub of: HiltOf,
    pub wood: Option<Id>,
    pub leather: Option<Id>,
    /// Plate's or scales' rivets (PRs 8 and 9; plate's Strap parts, the
    /// backing or laces are `leather`, by `fitting_use`).
    pub rivets: Option<Id>,
    /// What armour is fitted with, if anything.
    pub fitting: Option<super::Fitting>,
    /// A scale coat's backing, by the stock given: cloth or leather.
    pub backing: Option<crate::armour::torso::Backing>,
}
