//! Items, and carrying them in grids: the rules both sides check moves by. See
//! `docs/context/shared/item.md`.
//!
//! What a kind of item is (`ItemKind::def`) is a table here. An item itself is
//! its id and kind, and what is inside it. Everything a character carries is a
//! tree starting from their inventory: a grid of placed items, some of which have
//! grids of their own.

mod alchemy_def;
mod ammo_def;
mod bag_def;
mod category;
mod clothing_def;
mod coin;
mod compared;
mod def;
mod drop;
mod dye_def;
mod inventory;
mod item_category;
// Named after the type it holds, as every file here is.
mod blunt_def;
mod butchery_def;
mod feet_def;
mod food_def;
mod furniture_def;
mod glass_def;
mod glassblowing_def;
mod grid_of;
#[allow(clippy::module_inception)]
mod item;
mod item_def;
mod jewellery_def;
mod kind;
mod kind_all;
mod kind_weapons;
mod kitchen_def;
mod leather_def;
mod locked;
mod look_up;
mod lying;
mod made;
mod neck_def;
mod of_inn;
mod part_def;
mod placed;
mod pottery_def;
mod quality;
mod quest_def;
mod quest_items;
mod ranged_def;
mod refused;
mod saved;
mod saved_club;
mod scroll_def;
mod secrets;
mod set_def;
mod shape;
mod sheath_def;
mod shield_def;
mod smithing_def;
mod spoiled_def;
mod stack;
mod stock_def;
mod tack_def;
mod tailor_def;
mod tanning_def;
mod tool_def;
mod trap_def;
mod under_def;
mod wood_def;
mod woodwork_def;
mod worn_at;

pub use coin::{COINS, COINS_PER_NEXT, coin_items, coin_stacks};
pub use drop::{Drop, ODDS_OUT_OF, roll_drop};
pub use inventory::{
    Inventory, PLAYER_GRID_WIDTH, PLAYER_MAX_CELLS, PLAYER_MIN_CELLS, PayRefused, belt_slots,
    cells_for_strength, grams_off, hangs_from_belt,
};
pub use item::{Item, MadeAt};
pub use item_category::ItemCategory;
pub use item_def::{ContainerDef, ItemDef, WearDef};
pub use kind::ItemKind;
pub use made::Made;
pub use of_inn::{OfInn, strip_loose, strip_placed};
pub use placed::{Holder, Placed};
pub use quality::{Quality, artifact_name};
pub use refused::MoveRefused;
use saved::Saved;
pub use secrets::{Favour, Known};
pub use shape::{Rotation, Shape};
pub use stack::StackLimits;

/// The widest and tallest a shape can be.
pub const MAX_SHAPE_SIDE: u8 = 8;

/// How many grids deep things can go below the inventory: backpack, pouch, box.
pub const MAX_DEPTH: u32 = 3;

/// The inventory of a character saved before creature kinds, and of a new
/// `Inventory`. Otherwise they come from the kind of creature.
pub const INVENTORY_SIZE: (u8, u8) = (6, 4);

/// How many rows a holder (`ContainerDef::holder`: a keyring) shows at first,
/// before what is in it needs more (owner, 2026-11-17).
pub const HOLDER_FIRST_ROWS: u8 = 4;

#[cfg(test)]
mod add_tests;

#[cfg(test)]
mod bag_slot_tests;

#[cfg(test)]
mod coin_tests;

#[cfg(test)]
mod herb_pouch_tests;
#[cfg(test)]
mod holder_tests;
#[cfg(test)]
mod kinds_tests;
#[cfg(test)]
mod locked_tests;

#[cfg(test)]
mod look_up_tests;
#[cfg(test)]
mod quest_item_tests;

#[cfg(test)]
mod stack_tests;
#[cfg(test)]
mod strength_room_tests;

#[cfg(test)]
mod tests;
