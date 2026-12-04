//! How fine each material is within its category, and how heavy: first guesses.

use super::Material;

impl Material {
    /// How fine it is within its category, from 1. A first guess that rolls lean on.
    pub fn tier(self) -> u64 {
        match self {
            Self::Aquamarine
            | Self::Bronze
            | Self::BuffLeather
            | Self::Chitin
            | Self::Fur
            | Self::HardenedLeather
            | Self::Iron
            | Self::Stoneware
            | Self::Suede
            | Self::Topaz => 2,
            Self::Emerald
            | Self::Ruby
            | Self::Sapphire
            | Self::Silk
            | Self::Silver
            | Self::Steel => 3,
            Self::Adamantine | Self::Diamond | Self::DragonScale | Self::Gold | Self::Mithril => 4,
            // The plainest gems, bone, brass and copper, cork, cotton and the
            // other plain cloths, leather, straw, and every wood.
            _ => 1,
        }
    }

    /// How heavy it is, as tenths of a gram for each cubic centimetre. A first guess.
    pub fn density(self) -> u32 {
        match self {
            Self::Feathers => 1,
            Self::Cork | Self::Grass | Self::Straw => 2,
            Self::Felt => 3,
            Self::Rattan => 5,
            // Culms, hollow: lighter than their wall.
            Self::Bamboo => 6,
            Self::Wood => 7,
            // Trees' woods, seasoned (`wood.rs`).
            _ if let Some(wood) = self.wood() => wood.density,
            Self::Coir => 12,
            Self::Suede => 8,
            Self::BuffLeather | Self::Fur | Self::Leather => 9,
            Self::Rawhide | Self::Parchment => 12,
            Self::HardenedLeather => 11,
            Self::Chitin | Self::Horn | Self::Silk | Self::Wool => 13,
            Self::Gut | Self::Sinew => 13,
            Self::Cotton | Self::Hemp | Self::Linen | Self::Ramie => 15,
            Self::Haircloth => 14,
            Self::Bone => 19,
            // Fired clay, porous to dense, and glass (glass and pottery plan).
            Self::Earthenware => 18,
            Self::Stoneware => 23,
            Self::Porcelain => 24,
            Self::Glass => 25,
            Self::DragonScale => 20,
            // Half the weight of steel, as the stories have it.
            Self::Mithril => 39,
            Self::Steel => 78,
            Self::Tin => 73,
            Self::Pewter => 74,
            Self::Zinc => 71,
            Self::Iron => 79,
            Self::Brass => 85,
            Self::Bronze => 88,
            // Heavier and harder than steel, as the stories have it.
            Self::Adamantine => 95,
            Self::Copper => 90,
            Self::Silver => 105,
            Self::Gold => 193,
            Self::Lead => 113,
            // Emery's corundum and magnetite (jewellery plan PR 1).
            Self::Emery => 40,
            _ => 35,
        }
    }
}
