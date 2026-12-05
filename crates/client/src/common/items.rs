//! Items between modules: quality colours, giving, held stock and taking.

use bevy::prelude::*;
use shared::durability::FULL;
use shared::item::Quality;

/// What an item's name is written in when it has no quality.
pub const NO_QUALITY_NAME: Color = Color::srgb(0.9, 0.85, 0.75);

/// How far the bands on set items' edges have slid, in pixels.
#[derive(Resource, Default)]
pub struct BandShift(pub f32);

/// On what an item can be dropped on to give it to someone, for all of it to count.
#[derive(Component, Clone, Copy, Debug)]
pub struct TakesGifts(pub shared::id::Id);

/// Where the bag on the ground the pointer is on is, in units, if any: a click
/// there isn't on the map under it.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct HoveredBag(pub Option<shared::spot::Spot>);

/// How the bag the pointer is on looks (`HoveredBag`), for the hover box to
/// name it: a bag, a cask or logs.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct HoveredLoad(pub Option<shared::ground::Load>);

/// Who `StockCell` and `TakesGifts` say for the ground under the player, which is
/// nobody's.
pub const GROUND: shared::id::Id = shared::id::Id::NOBODY;

/// Something held over what `TakesGifts`.
#[derive(Clone, Copy, Debug)]
pub struct HeldGift {
    pub to: shared::id::Id,
    pub item: shared::id::Id,
    pub rotation: shared::item::Rotation,
    /// Where its shape's top left corner is, in logical pixels.
    pub corner: Vec2,
}

/// What is held over what `TakesGifts` now.
#[derive(Resource, Default)]
pub struct HeldOverGifts(pub Option<HeldGift>);

/// Opens a carried lantern's fuel panel (`lantern`): a double click or double
/// tap on it (`inventory`).
#[derive(Message, Clone, Copy, Debug)]
pub struct OpenLantern(pub shared::id::Id);

/// It was let go there, and is on its way to them.
#[derive(Message, Clone, Copy, Debug)]
pub struct GaveItem(pub HeldGift);

/// On a cell of something someone has to trade, and its label: a press picks it up
/// by this cell.
#[derive(Component, Clone, Debug)]
pub struct StockCell {
    pub with: shared::id::Id,
    pub item: shared::item::Item,
    pub rotation: shared::item::Rotation,
    pub grip: (u8, u8),
    /// Already in the trade (a shop's stock being bought, its copy in the
    /// Buying box): a press doesn't pick it up, a right-click or two taps
    /// take it out of the trade.
    pub stays: bool,
}

/// What is held that is still someone else's, if anything: not drawn where it was.
#[derive(Resource, Default, PartialEq)]
pub struct HeldStock(pub Option<shared::id::Id>);

/// It was taken from who they are trading with, and is on its way to the inventory.
#[derive(Message, Clone, Copy, Debug)]
pub struct TookItem {
    pub with: shared::id::Id,
    pub item: shared::id::Id,
}

/// What each quality of item looks like: a name in it, an edge around it.
pub fn quality_colour(quality: Quality) -> Color {
    match quality {
        Quality::Poor => Color::srgb(0.62, 0.62, 0.62),
        Quality::Common => Color::srgb(1.0, 1.0, 1.0),
        Quality::Uncommon => Color::srgb(0.12, 0.85, 0.2),
        Quality::Rare => Color::srgb(0.2, 0.5, 1.0),
        Quality::Epic => Color::srgb(0.7, 0.3, 0.95),
        Quality::Legendary => Color::srgb(1.0, 0.55, 0.05),
        Quality::Artifact => Color::srgb(1.0, 0.84, 0.25),
    }
}

/// An item's condition (durability plan PR 1, owner) is coloured by how well
/// it works (`shared::durability::effectiveness`), not the condition itself:
/// red when it does nothing to green when it works fully.
/// Working not at all, half and fully.
const BROKEN: [f32; 3] = [0.80, 0.18, 0.15];
const HALF: [f32; 3] = [0.92, 0.66, 0.12];
const WHOLE: [f32; 3] = [0.25, 0.75, 0.25];

/// The colour for an effectiveness in hundredths of a percent.
pub fn condition_colour(effectiveness: u16) -> Color {
    let share = effectiveness.min(FULL) as f32 / FULL as f32;
    let (from, to, along) = match share < 0.5 {
        true => (BROKEN, HALF, share * 2.0),
        false => (HALF, WHOLE, (share - 0.5) * 2.0),
    };
    let mix = |i: usize| from[i] + (to[i] - from[i]) * along;
    Color::srgb(mix(0), mix(1), mix(2))
}
