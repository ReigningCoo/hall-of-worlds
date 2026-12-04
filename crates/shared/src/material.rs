//! What things are made of. A first table for trying this out: the owner means to
//! flesh out materials later, with money values and more categories (fabric, wood).
//! See `docs/context/shared/item.md`.

use serde::{Deserialize, Serialize};

/// What sort of thing a material is, which decides what it can be used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Bone,
    Gem,
    /// Hides: soft, hardened (cuir bouilli) or thick buff.
    Leather,
    Metal,
    /// Rocks and minerals that are no gems: the abrasives (jewellery plan).
    Mineral,
    /// Plant stuff other than timber: rattan, cork, straw, grass.
    Plant,
    /// Cloth and the fibres it is woven from: linen, hemp and ramie from plants,
    /// wool and haircloth (goat or horse hair) from animals, silk, cotton, felt.
    Textile,
    Wood,
}

/// A material. Saved by name, so new ones can go anywhere in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Material {
    Acacia,
    Adamantine,
    Alder,
    Amethyst,
    Apple,
    Aquamarine,
    Ash,
    Aspen,
    Avocado,
    Bamboo,
    Banana,
    Baobab,
    Beech,
    Birch,
    Bone,
    Brass,
    BrazilNut,
    Bronze,
    BuffLeather,
    Cashew,
    Cedar,
    Cherry,
    Chestnut,
    Chitin,
    Citrine,
    Citrus,
    Coir,
    Copper,
    Cork,
    Cotton,
    Cypress,
    Diamond,
    /// Crushed diamond (bort), the abrasive that cuts every gem (jewellery
    /// plan PR 1).
    DiamondDust,
    DouglasFir,
    DragonScale,
    Durian,
    Ebony,
    Elm,
    Emerald,
    /// A dark rock of corundum, crushed for an abrasive that cuts gems up
    /// to topaz (jewellery plan PR 1).
    Emery,
    Felt,
    /// Feathers, glued or tied on: a shield's face (shields plan).
    Feathers,
    Fig,
    Fir,
    Fur,
    Garnet,
    Gold,
    /// Grass and leaves, hung from a band (the grass skirt).
    Grass,
    Guava,
    Gut,
    Haircloth,
    HardenedLeather,
    Hazel,
    Hemp,
    Hickory,
    HolmOak,
    Horn,
    Iron,
    Jackwood,
    Juniper,
    Kapok,
    Kola,
    Larch,
    Lead,
    Leather,
    Linden,
    Linen,
    Lychee,
    Macadamia,
    Mahogany,
    Mango,
    Maple,
    Marula,
    Mesquite,
    Mithril,
    Mopane,
    Mulberry,
    Oak,
    Olive,
    Onyx,
    Palm,
    /// Animal skin scraped thin and dried: a shield's face (shields plan).
    Parchment,
    Papaya,
    Pear,
    Peridot,
    Persimmon,
    Pili,
    Pine,
    Pistachio,
    Plum,
    /// Poplar: light, tough timber for shields (shields plan).
    Poplar,
    Ramie,
    Rattan,
    Rawhide,
    RedCedar,
    Ruby,
    Saguaro,
    Sandalwood,
    Sapphire,
    Shea,
    Silk,
    Silver,
    Sinew,
    Spruce,
    Steel,
    Straw,
    Suede,
    Tamarind,
    Teak,
    Terminalia,
    Thorn,
    /// Tin: soft and white, alloyed with copper into bronze (smithing plan).
    Tin,
    Topaz,
    Walnut,
    Whitewood,
    Willow,
    Wood,
    Wool,
    Yew,
    /// Zinc: brittle and grey, alloyed with copper into brass (smithing plan).
    Zinc,
}

impl Material {
    pub fn category(self) -> Category {
        match self {
            Self::Bone | Self::Chitin | Self::DragonScale | Self::Horn => Category::Bone,
            Self::BuffLeather
            | Self::Fur
            | Self::Gut
            | Self::HardenedLeather
            | Self::Leather
            | Self::Parchment
            | Self::Rawhide
            | Self::Sinew
            | Self::Suede => Category::Leather,
            Self::Adamantine
            | Self::Brass
            | Self::Bronze
            | Self::Copper
            | Self::Gold
            | Self::Iron
            | Self::Lead
            | Self::Mithril
            | Self::Silver
            | Self::Steel
            | Self::Tin
            | Self::Zinc => Category::Metal,
            Self::Bamboo | Self::Coir | Self::Cork | Self::Grass | Self::Rattan | Self::Straw => {
                Category::Plant
            }
            Self::Cotton
            | Self::Feathers
            | Self::Felt
            | Self::Haircloth
            | Self::Hemp
            | Self::Linen
            | Self::Ramie
            | Self::Silk
            | Self::Wool => Category::Textile,
            Self::DiamondDust | Self::Emery => Category::Mineral,
            Self::Wood => Category::Wood,
            _ if self.wood().is_some() => Category::Wood,
            _ => Category::Gem,
        }
    }
}

mod all;
mod hardness;
mod name;
mod properties;
mod wood;

pub use hardness::Hardness;
pub use wood::{WOODS, Wood};

#[cfg(test)]
mod tests;
