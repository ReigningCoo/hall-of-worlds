//! Which kinds wear with use, and how (`Wears`): each family has its own
//! effect on what the item does and its own wear rules (PRs 3 and 4).

use crate::item::{ItemCategory, ItemKind};

/// How an item wears and what wear does to it (owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wears {
    /// Weapons, melee and ranged: harm × effectiveness.
    Weapon,
    /// Armour pieces: protection × effectiveness.
    Armour,
    /// Shields: block power and stopping shots × effectiveness.
    Shield,
    /// Crafting and other tools: a lower tool quality; cleaned, not repaired.
    Tool,
    /// Footwear, worn by walking on the ground under it.
    Footwear,
    /// Clothes and underclothes, slowly while worn.
    Clothes,
    /// Bags, sheaths and other holders: slower to put in and take out.
    Bag,
}

/// How `kind` wears, if it does. Every kind is decided by its category, so
/// a new one is covered: jewellery, food, valuables, materials, ammunition
/// (its own `damaged` flag for now), furniture, casks, vessels, bottles,
/// keys and quest items don't wear; every carried tool does, whatever craft
/// it is for (woodwork, smithing, leatherwork, tailoring, jewellery,
/// glassblowing, pottery, the kitchen, alchemy).
pub fn wears(kind: ItemKind) -> Option<Wears> {
    match kind.category() {
        ItemCategory::Weapons if kind.is_ammo() => None,
        ItemCategory::Weapons => Some(Wears::Weapon),
        ItemCategory::Armour if kind == ItemKind::Shield => Some(Wears::Shield),
        ItemCategory::Armour => Some(Wears::Armour),
        ItemCategory::Clothing if is_footwear(kind) => Some(Wears::Footwear),
        ItemCategory::Clothing => Some(Wears::Clothes),
        ItemCategory::Containers => Some(Wears::Bag),
        ItemCategory::Other if is_tool(kind) => Some(Wears::Tool),
        ItemCategory::Jewellery
        | ItemCategory::Food
        | ItemCategory::Valuables
        | ItemCategory::Materials
        | ItemCategory::Other => None,
    }
}

/// Shoes, boots, sandals, clogs and slippers (Middle on the feet).
fn is_footwear(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Shoes
            | ItemKind::Boots
            | ItemKind::Sandals
            | ItemKind::Clogs
            | ItemKind::Slippers
    )
}

/// Every tool in the Other category: crafts' tools, alchemy's apparatus,
/// the kitchen's, spanning tools, the lantern and the tap.
fn is_tool(kind: ItemKind) -> bool {
    kind.is_smithing_tool()
        || kind.is_leather_tool()
        || kind.is_tailor_tool()
        || kind.is_jewellery_tool()
        || kind.is_glassblowing_tool()
        || kind.is_pottery_tool()
        || kind.is_spanning_tool()
        || matches!(
            kind,
            ItemKind::Pan
                | ItemKind::Bowl
                | ItemKind::Sieve
                | ItemKind::Saw
                | ItemKind::Froe
                | ItemKind::Drawknife
                | ItemKind::Chisel
                | ItemKind::Whetstone
                | ItemKind::OilPress
                | ItemKind::MortarAndPestle
                | ItemKind::Retort
                | ItemKind::Alembic
                | ItemKind::Cupel
                | ItemKind::Filter
                | ItemKind::Pelican
                | ItemKind::Cauldron
                | ItemKind::Lantern
                | ItemKind::Tap
        )
}
