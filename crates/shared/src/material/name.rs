//! What each material is called. Trees' woods are named in `wood.rs`.

use super::Material;

impl Material {
    pub fn name(self) -> &'static str {
        if let Some(wood) = self.wood() {
            return wood.name;
        }
        match self {
            Self::Adamantine => "Adamantine",
            Self::Amethyst => "Amethyst",
            Self::Aquamarine => "Aquamarine",
            Self::Bamboo => "Bamboo",
            Self::Bone => "Bone",
            Self::Brass => "Brass",
            Self::Bronze => "Bronze",
            Self::BuffLeather => "Buff Leather",
            Self::Chitin => "Chitin",
            Self::Citrine => "Citrine",
            Self::Coir => "Coir",
            Self::Copper => "Copper",
            Self::Cork => "Cork",
            Self::Cotton => "Cotton",
            Self::Diamond => "Diamond",
            Self::DiamondDust => "Diamond Dust",
            Self::DragonScale => "Dragon Scale",
            Self::Earthenware => "Earthenware",
            Self::Emerald => "Emerald",
            Self::Emery => "Emery",
            Self::Feathers => "Feathers",
            Self::Felt => "Felt",
            Self::Fur => "Fur",
            Self::Garnet => "Garnet",
            Self::Glass => "Glass",
            Self::Gold => "Gold",
            Self::Gut => "Gut",
            Self::Grass => "Grass",
            Self::Haircloth => "Haircloth",
            Self::HardenedLeather => "Hardened Leather",
            Self::Hemp => "Hemp",
            Self::Horn => "Horn",
            Self::Iron => "Iron",
            Self::Lead => "Lead",
            Self::Leather => "Leather",
            Self::Linen => "Linen",
            Self::Mithril => "Mithril",
            Self::Onyx => "Onyx",
            Self::Parchment => "Parchment",
            Self::Peridot => "Peridot",
            Self::Pewter => "Pewter",
            Self::Porcelain => "Porcelain",
            Self::Ramie => "Ramie",
            Self::Rattan => "Rattan",
            Self::Rawhide => "Rawhide",
            Self::Ruby => "Ruby",
            Self::Sapphire => "Sapphire",
            Self::Silk => "Silk",
            Self::Sinew => "Sinew",
            Self::Silver => "Silver",
            Self::Steel => "Steel",
            Self::Stoneware => "Stoneware",
            Self::Straw => "Straw",
            Self::Suede => "Suede",
            Self::Tin => "Tin",
            Self::Topaz => "Topaz",
            Self::Zinc => "Zinc",
            Self::Wood => "Wood",
            Self::Wool => "Wool",
            // Trees' woods, named above.
            _ => "Wood",
        }
    }
}
