//! Scribing a spell scroll (the Grimoire's Scribe): a spell from the
//! scribe's own book, one they can cast, written on `PARCHMENT_GRAMS` of a
//! carried piece of Parchment with one scroll's worth of a carried bottle of
//! Ink, for the spell's Mana cost. The server takes them and gives the scroll.

use serde::{Deserialize, Serialize};

use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind};
use crate::material::Material;
use crate::potion::Liquid;

/// Parchment one scroll uses, in grams (Claude's first guess, as a recipe
/// scroll weighs).
pub const PARCHMENT_GRAMS: u32 = 20;

/// Scrolls a full bottle of Ink writes (Claude's first guess): each uses one,
/// the bottle left empty after the last.
pub const INK_SCROLLS: u8 = 10;

/// Why a scroll can't be scribed now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScribeRefused {
    /// The spell isn't in the book.
    NotInBook,
    /// The scribe can't cast it (a where not unlocked yet).
    CantCast,
    /// No carried piece of Parchment has enough left.
    NoParchment,
    /// No carried bottle holds Ink.
    NoInk,
    /// Not enough Mana for the spell's cost.
    NoMana,
}

impl ScribeRefused {
    /// Why, in a few words, for the Grimoire's tip and logs.
    pub fn words(self) -> &'static str {
        match self {
            Self::NotInBook => "That spell isn't in your spellbook.",
            Self::CantCast => "You can't cast that spell yet.",
            Self::NoParchment => "Scribing needs a piece of Parchment.",
            Self::NoInk => "Scribing needs a bottle of Ink.",
            Self::NoMana => "You haven't the Mana to scribe it.",
        }
    }
}

/// What a scroll is written with: the stacks carried, by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Supplies {
    pub parchment: Id,
    pub ink: Id,
}

impl Item {
    /// Whether it is a carried piece of Parchment with a scroll's worth left.
    pub fn is_scroll_parchment(&self) -> bool {
        self.kind == ItemKind::Leather
            && (self.stock()).is_some_and(|stock| {
                stock.material == Material::Parchment && stock.grams >= PARCHMENT_GRAMS
            })
    }

    /// How many scrolls the Ink in it still writes, if it is a bottle of Ink.
    pub fn ink_left(&self) -> Option<u8> {
        match self.bottle()?.liquid {
            Some(Liquid::Ink(left)) if left > 0 => Some(left),
            _ => None,
        }
    }
}

impl Inventory {
    /// The Parchment and Ink a scroll would be written with: the smallest
    /// piece of Parchment and the emptiest bottle of Ink carried (bags too,
    /// never a quest item), so partly used ones go first.
    pub fn scroll_supplies(&self) -> Result<Supplies, ScribeRefused> {
        let parchment = self.stacks_where(Item::is_scroll_parchment);
        let parchment = parchment.min_by_key(|(piece, _)| piece.stock().map(|s| s.grams));
        let parchment = parchment.ok_or(ScribeRefused::NoParchment)?.0.id;
        let ink = self.stacks_where(|item| item.ink_left().is_some());
        let ink = ink.min_by_key(|(bottle, _)| bottle.ink_left());
        let ink = ink.ok_or(ScribeRefused::NoInk)?.0.id;
        Ok(Supplies { parchment, ink })
    }
}

/// What a bottle of Ink holds after one scroll: one fewer, or nothing (an
/// empty bottle) after its last.
pub fn ink_after(left: u8) -> Option<Liquid> {
    (left > 1).then(|| Liquid::Ink(left - 1))
}
