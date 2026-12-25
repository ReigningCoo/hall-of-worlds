//! What one run makes as items to show, as the server makes them at the
//! least quality: a cut stone, a ring or necklace with its gems reset, each
//! row's blank when a making stops short of the Burnisher, or the finished
//! ring or necklace; their names, the chance, and what a design takes.

use bevy::prelude::*;
use shared::craft::{CERTAIN, Draft};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind};
use shared::jewellery::{JewelChecked, JewelJob, cut_stone, made_blanks, made_item, reset};

/// The stand-in id what a run makes is shown under.
const SHOWN: u64 = 0x7E3E_0000;

/// What one run makes, to show: the main thing first.
pub(super) fn products(checked: &JewelChecked, wearer: CreatureKind) -> Vec<Item> {
    let planned = &checked.planned;
    let quality = planned.quality;
    checked.with_work(|work| match &checked.job {
        JewelJob::Cut { .. } => {
            (cut_stone(work, &checked.job, quality, Id::stand_in(SHOWN)).into_iter()).collect()
        }
        JewelJob::Reset => (work.top.and_then(|piece| reset(piece, work.gems)))
            .map(|(piece, _)| piece)
            .into_iter()
            .collect(),
        JewelJob::Make {
            finishing: true, ..
        } => {
            let mut ids = stand_ins();
            let done = (&planned.history, quality);
            made_item(
                work,
                &checked.job,
                &checked.uses,
                done,
                wearer,
                checked.rolls,
                None,
                &mut ids,
            )
            .ok()
            .into_iter()
            .collect()
        }
        JewelJob::Make { .. } => {
            let mut ids = stand_ins();
            let done = (&checked.histories, quality);
            made_blanks(
                work,
                &checked.job,
                &checked.uses,
                done,
                checked.rolls,
                None,
                &mut ids,
            )
        }
    })
}

/// "Common Gold Ring", "Rare Silver Ring Blank and Rare Silver Mount".
pub(super) fn product_name(items: &[Item]) -> String {
    let named: Vec<String> = (items.iter())
        .map(|item| {
            let quality = item.quality.map_or(String::new(), |q| format!("{q:?} "));
            format!("{quality}{}", item.name())
        })
        .collect();
    named.join(" and ")
}

/// "Chance 87.5%" (over certain shown as 100%).
pub(super) fn chance_words(chance: u32) -> String {
    let chance = chance.min(CERTAIN);
    let whole = chance / (CERTAIN / 100);
    let tenths = chance % (CERTAIN / 100) / (CERTAIN / 1000);
    match tenths {
        0 => format!("Chance {whole}%"),
        tenths => format!("Chance {whole}.{tenths}%"),
    }
}

/// What a design takes.
pub(super) fn needs_words(draft: &Draft) -> &'static str {
    match draft.kind {
        ItemKind::Ring => {
            "A ring: cast a band in the Crucible from an ingot and shape it with the \
            Jeweller's Hammer; the Blowpipe solders settings for cut stones, the Graver \
            engraves, and a Burnisher last sets the stones and finishes it."
        }
        ItemKind::Necklace => {
            "A necklace: its strand in the top row (a chain from the Crucible, Draw Plate \
            and Pliers, or a torc from the Crucible and Hammer), an ornament cast in the \
            bottom row, joined by the Blowpipe or Pliers over both rows (a leather cord goes \
            in that joining step); a Burnisher last sets the stones and finishes it."
        }
        _ => "Jewellery makes only rings and necklaces.",
    }
}

/// The colour a run fills the steps with at its end: gold.
pub(super) const GLOW: Color = Color::srgb(0.85, 0.68, 0.2);
