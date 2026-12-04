//! What a kilogram of each material is worth: first guesses.

use crate::material::{Category, Material};

/// How much dearer each tier is than the plainest (tiers 1 to 4).
const TIER_TIMES: [u64; 4] = [1, 3, 10, 40];

/// A gem's worth a kilogram by tier: 20 copper a gram for the plainest up to
/// 2,000 for diamonds.
const GEM_PER_KG: [u64; 4] = [20_000_000, 100_000_000, 500_000_000, 2_000_000_000];

/// A kilogram of `material` in fine units. Metals are each their own, as
/// silver and gold are worth far more than their tier says.
pub fn per_kg(material: Material) -> u64 {
    let tier = (material.tier().clamp(1, 4) - 1) as usize;
    match material {
        // Soft and common, cheaper than copper: sling bullets.
        Material::Lead => 5_000,
        Material::Zinc => 5_500,
        Material::Copper => 6_000,
        // Scarce, so dearer than copper: the dearer half of bronze.
        Material::Tin => 9_000,
        // Mostly tin, a little cheaper for its lead.
        Material::Pewter => 8_500,
        Material::Iron => 8_000,
        Material::Brass => 10_000,
        Material::Bronze => 12_000,
        Material::Steel => 20_000,
        Material::Silver => 1_000_000,
        Material::Mithril => 2_000_000,
        Material::Adamantine => 3_000_000,
        Material::Gold => 12_000_000,
        // Abrasives (jewellery plan PR 1): emery dug and crushed; diamond
        // dust (bort) far dearer, though a hundredth of a cut diamond's.
        Material::Emery => 4_000,
        Material::DiamondDust => 20_000_000,
        _ => match material.category() {
            Category::Gem => GEM_PER_KG[tier],
            category => plainest(category) * TIER_TIMES[tier],
        },
    }
}

/// A kilogram of the plainest material of a category.
fn plainest(category: Category) -> u64 {
    match category {
        Category::Wood => 1_000,
        Category::Plant => 1_500,
        Category::Bone => 4_000,
        Category::Leather | Category::Textile => 6_000,
        Category::Metal => 8_000,
        Category::Mineral => 4_000,
        // Glass and fired clay (glass and pottery plan): a kilogram of glass
        // 5 copper, of earthenware 2 (stoneware 6, porcelain 20 by tier).
        Category::Glass => 5_000,
        Category::Ceramic => 2_000,
        Category::Gem => GEM_PER_KG[0],
    }
}
