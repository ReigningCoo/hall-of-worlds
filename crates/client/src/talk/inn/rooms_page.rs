//! The Rooms page on Garrick's and the barkeeps' panels (owner,
//! 2026-12-17): every own room by name, smallest first. The one the
//! character has reads "Owned"; a larger one has its price as a button
//! (`room.<tier>`); a smaller one is faint, as rooms are never given up for
//! a smaller one. Under them, what they said of a room just bought or one
//! that couldn't be.

use shared::inn::{CORNER_TIER, OPEN_TIER, RoomTiers, room_name_id, room_price};
use shared::lang::{Args, Lang};

use super::state::InnTalk;
use crate::common::coins_words;
use crate::dom::Dom;
use crate::quests::{or_partly, plain};
use crate::talk::quests_page::Ids;

/// What one room's row shows after its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum RoomRow {
    /// The room the character has.
    Owned,
    /// Larger, for sale: its price's words, on its button.
    ForSale(String),
    /// Smaller than the one had: faint, not for sale.
    Smaller,
}

/// Every room, smallest first: its tier, its name and its row.
pub(super) fn rows(had: RoomTiers, lang: &Lang) -> Vec<(u8, String, RoomRow)> {
    (OPEN_TIER..=CORNER_TIER)
        .map(|tier| {
            let name = plain(lang, &room_name_id(tier));
            let row = match room_price(tier) {
                _ if had.has(tier) => RoomRow::Owned,
                Some(price) if had.may_buy(tier) => {
                    let args = Args::new().text("price", coins_words(price));
                    RoomRow::ForSale(or_partly(lang.render("inn-room-buy", &args)))
                }
                _ => RoomRow::Smaller,
            };
            (tier, name, row)
        })
        .collect()
}

/// Writes the Rooms page: a row each, numbered by its tier, so a press on
/// `room.<tier>` is that room.
pub(super) fn write_rooms(ids: &Ids, talk: &InnTalk, had: RoomTiers, lang: &Lang, dom: &mut Dom) {
    dom.set_text(&ids.of("rooms_head"), plain(lang, "inn-rooms-head"));
    dom.empty(&ids.of("rooms"));
    for (tier, name, row) in rows(had, lang) {
        let at = usize::from(tier);
        let template = match row {
            RoomRow::Owned => "room_owned",
            RoomRow::ForSale(_) => "room_sale",
            RoomRow::Smaller => "room_smaller",
        };
        dom.copy_template(&ids.of(template), &ids.of("rooms"), at);
        dom.set_text(&ids.at("room_name", at), name);
        match row {
            RoomRow::Owned => {
                dom.set_text(&ids.at("room_owned", at), plain(lang, "inn-room-owned"))
            }
            RoomRow::ForSale(price) => dom.set_text(&ids.at("room", at), price),
            RoomRow::Smaller => {}
        }
    }
    let said = talk.sold.then(|| plain(lang, "inn-room-bought"));
    for (name, words) in [
        ("rooms_said", said),
        ("rooms_refused", talk.rooms_refused.clone()),
    ] {
        dom.set_flag(&ids.of(name), "hidden", words.is_none());
        dom.set_text(&ids.of(name), words.unwrap_or_default());
    }
}

#[cfg(test)]
mod tests;
