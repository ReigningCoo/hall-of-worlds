//! Hardness of materials and toughness by quality, for wear when two things
//! meet (owner: steel 100). Used from PR 3 on; first guesses.

use crate::item::Quality;
use crate::material::{Category, Material};

/// Flesh, cloth and natural hides: soft, so a blade meeting only them
/// barely wears.
pub const SOFT: u16 = 10;

/// How hard a material is, steel 100 (owner's rough table: wood 25, leather
/// 30, bronze 70, iron 80, mithril 150, adamantine 200).
pub fn hardness(material: Material) -> u16 {
    use Material::*;
    match material {
        Adamantine => 200,
        Mithril => 150,
        Steel => 100,
        Iron => 80,
        Bronze => 70,
        Brass => 65,
        Copper => 50,
        Silver | Zinc => 40,
        Gold | Pewter => 30,
        Tin => 25,
        Lead => 15,
        DragonScale => 120,
        Chitin => 50,
        HardenedLeather | Rawhide => 40,
        Horn | Bone => 35,
        _ => by_category(material.category()),
    }
}

/// A material's hardness when nothing above names it.
fn by_category(category: Category) -> u16 {
    match category {
        Category::Gem => 100,
        Category::Metal => 60,
        Category::Mineral => 60,
        Category::Glass => 50,
        Category::Ceramic => 45,
        Category::Bone => 35,
        Category::Leather => 30,
        Category::Wood => 25,
        Category::Plant => 15,
        Category::Textile => SOFT,
    }
}

/// Toughness by quality (owner): Common 100, 15 more a step above, Poor 85.
/// Wear is divided by it, and decay's lifetimes lengthened by it.
pub fn toughness(quality: Option<Quality>) -> u16 {
    match quality.unwrap_or_default() {
        Quality::Poor => 85,
        Quality::Common => 100,
        Quality::Uncommon => 115,
        Quality::Rare => 130,
        Quality::Epic => 145,
        Quality::Legendary => 160,
        Quality::Artifact => 175,
    }
}
