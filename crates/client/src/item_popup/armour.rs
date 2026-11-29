//! Armour's lines in its popup (weapon damage and armour plan PR 2): what it
//! takes off each damage type, "Cut −25%, Stab −24%, Blunt −20%", and what it
//! covers, "Covers Torso 100%, Arms 80%" (`shared::protection`). A set made
//! differently in places gets a line per place, "Neck 90%: Cut −23%, ...".
//! The figures are the piece's own: "Working at N%" says when they are less.

use shared::combat::DamageType;
use shared::creature::Location;
use shared::item::Item;
use shared::lang::{Args, Lang};
use shared::protection::{Piece, Reduction, pieces};

use crate::common::written;

/// The armour lines for `item`, or nothing for what is not armour.
pub(super) fn armour_lines(item: &Item, lang: &Lang) -> Vec<String> {
    let found = pieces(item);
    let Some(first) = found.first() else {
        return Vec::new();
    };
    let reduction = |piece: &Piece| Reduction::of(piece.construction, piece.material, item.quality);
    if found
        .iter()
        .all(|piece| reduction(piece) == reduction(first))
    {
        let places: Vec<String> = found.iter().map(|piece| cover_words(piece, lang)).collect();
        let args = Args::new().text("places", places.join(", "));
        return vec![
            figures(reduction(first), lang),
            written(lang.render("item-covers", &args)),
        ];
    }
    found
        .iter()
        .map(|piece| {
            let args = Args::new()
                .text("cover", cover_words(piece, lang))
                .text("figures", figures(reduction(piece), lang));
            written(lang.render("item-armour-place", &args))
        })
        .collect()
}

/// "Cut −25%, Stab −24%, Blunt −20%".
fn figures(reduction: Reduction, lang: &Lang) -> String {
    let parts: Vec<String> = DamageType::ALL
        .into_iter()
        .map(|kind| {
            let args = Args::new()
                .text("type", type_key(kind))
                .text("percent", percent(reduction.of_type(kind)));
            written(lang.render("item-armour-share", &args))
        })
        .collect();
    parts.join(", ")
}

/// "Torso 100%".
fn cover_words(piece: &Piece, lang: &Lang) -> String {
    let args = Args::new()
        .text("place", place_key(piece.location))
        .text("percent", percent(piece.cover));
    written(lang.render("item-cover-place", &args))
}

/// Per mille as a whole percentage, rounded.
fn percent(per_mille: u32) -> String {
    ((per_mille + 5) / 10).to_string()
}

fn type_key(kind: DamageType) -> &'static str {
    match kind {
        DamageType::Cut => "cut",
        DamageType::Stab => "stab",
        DamageType::Blunt => "blunt",
    }
}

fn place_key(location: Location) -> &'static str {
    match location {
        Location::Head => "head",
        Location::Neck => "neck",
        Location::Shoulders => "shoulders",
        Location::Arms => "arms",
        Location::Wings => "wings",
        Location::Torso => "torso",
        Location::Waist => "waist",
        Location::Hands => "hands",
        Location::Fingers => "fingers",
        Location::Legs => "legs",
        Location::Feet => "feet",
        Location::Forelegs => "forelegs",
        Location::Hindlegs => "hindlegs",
        Location::Tail => "tail",
        Location::Back => "back",
        Location::Held => "held",
    }
}

#[cfg(test)]
mod tests;
