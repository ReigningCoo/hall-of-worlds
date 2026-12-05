//! How an item is repaired (`Method`), from how it wears and what it is
//! made of: edges honed, metal peened, mail mended with new rings, leather
//! and cloth stitched, wood carved and patched, and crafting tools only
//! cleaned (owner).

use crate::armour::Construction;
use crate::blade::Family;
use crate::item::Item;
use crate::material::Category;
use crate::smithing::{POWER, PRECISION};
use crate::woodwork::CARVING;

use super::super::Wears;

/// One way of repairing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// A blade's edge on a Whetstone, or a Forge's Grindstone.
    Sharpen,
    /// Metal hammered back into shape with a smith's hammer on a Small Anvil
    /// or a Forge's Anvil: plate, metal heads and fittings.
    Peen,
    /// Mail: broken links replaced with new rings, with Mail Pliers.
    Mail,
    /// Leather, cloth and footwear sewn with an Awl and thread.
    Stitch,
    /// Wood (shafts, bows, wooden shields, clogs) carved and patched with a
    /// Chisel or Drawknife and a little wood.
    Carve,
    /// A crafting tool cleaned: no skill or materials, a short time, back to
    /// its ceiling (owner).
    Clean,
}

impl Method {
    /// The sub-skill that decides how much comes back, practised by it:
    /// Smithing's Precision for sharpening and mail, Power for peening,
    /// Leatherwork's Stitching, Woodwork's Carving. Cleaning has none.
    pub fn sub_skill(self) -> Option<&'static str> {
        Some(match self {
            Self::Sharpen | Self::Mail => PRECISION,
            Self::Peen => POWER,
            Self::Stitch => crate::leatherwork::STITCHING,
            Self::Carve => CARVING,
            Self::Clean => return None,
        })
    }

    /// "Sharpening", "Peening", ... for the progress bar's words.
    pub fn verb(self) -> &'static str {
        match self {
            Self::Sharpen => "Sharpening",
            Self::Peen => "Peening",
            Self::Mail => "Mending",
            Self::Stitch => "Stitching",
            Self::Carve => "Patching",
            Self::Clean => "Cleaning",
        }
    }
}

/// How `item` is repaired, if it wears at all: crafting tools are cleaned,
/// mail mended, a metal blade sharpened, anything else by what it is made
/// of (metal peened, leather and cloth stitched, wood, bone and plant stuff
/// carved). `None` for what doesn't wear or nothing here can mend (glass,
/// stone).
pub fn method(item: &Item) -> Option<Method> {
    let wears = super::super::wears(item.kind)?;
    if wears == Wears::Tool {
        return Some(Method::Clean);
    }
    let construction = item
        .form
        .as_ref()
        .and_then(|form| form.armour_construction());
    if matches!(
        construction,
        Some(Construction::Mail | Construction::RingMail | Construction::MailAndPlate)
    ) {
        return Some(Method::Mail);
    }
    let category = crate::value::main_material(item).map(|material| material.category());
    match category? {
        Category::Metal if is_blade(item) => Some(Method::Sharpen),
        Category::Metal => Some(Method::Peen),
        Category::Leather | Category::Textile => Some(Method::Stitch),
        Category::Wood | Category::Bone | Category::Plant => Some(Method::Carve),
        Category::Gem | Category::Mineral | Category::Glass | Category::Ceramic => None,
    }
}

/// Whether it is a bladed weapon: knives to polearms, edged.
fn is_blade(item: &Item) -> bool {
    Family::ALL.iter().any(|family| family.kind() == item.kind)
}
