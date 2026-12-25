//! Stock: the in-between materials crafts work from (crafting foundations PR 1,
//! owner 2026-12-01): ingots of a metal, leather of an animal by its tannage,
//! cloth of a fibre and weave, thread of a fibre, planks of a wood, and (glass
//! and pottery plan PR 1) glass of a colour and clay of a body.
//!
//! Each piece is one item keeping its own grams (`StockForm`), with quality.
//! Pieces of the same stock, material, animal, weave and quality join into one
//! when one is let go of on the other, as long as the joined piece takes the
//! same cells (`joins`); a craft takes grams off a piece, leaving a smaller one
//! (`take_grams`). Shops sell them first (blacksmiths ingots, leatherworkers
//! leather, tailors cloth and thread, carpenters planks); smelting, tanning,
//! weaving and sawing belong to the crafts that use them.

mod dev;
mod form;
mod kind;
mod pieces;
mod shop;

pub use dev::{dev_stock, glass_colour, hide_animals};
pub use form::StockForm;
pub use kind::{ABRASIVES, Stock};
pub use pieces::{joins, new_item, new_pieces, take_grams};
pub use shop::{jewellers_ingot, shop_material};

#[cfg(test)]
mod tests;
