//! What one run makes as an item to show, as the server makes it at the
//! least quality: the fibre, thread or cloth a process gives (as stock), or
//! what a design makes (`tailoring::make`); its name, its chance, and what
//! a design takes.

use bevy::prelude::*;
use shared::craft::{CERTAIN, Draft, Planned};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::Item;
use shared::stock::new_item;
use shared::tailoring::{Product, TailorChecked, make};

/// The stand-in id what a run makes is shown under.
const SHOWN: u64 = 0x7A11_0000;

/// What one run makes, to show.
pub(super) fn product_item(checked: &TailorChecked, wearer: CreatureKind) -> Option<Item> {
    let quality = planned(checked).quality;
    match checked {
        TailorChecked::Process(process) => Some(new_item(
            process.processed.form.clone(),
            quality,
            Id::stand_in(SHOWN),
            None,
        )),
        TailorChecked::Make(made) => made.with_making(|making| {
            let mut ids = stand_ins();
            let history = made.planned.history.clone();
            // The work piece `check_tailoring` worked out its uses for.
            let work_piece = Id::stand_in(0);
            let made_as = (&made.product, &made.uses);
            make(
                making, made_as.0, made_as.1, history, quality, wearer, work_piece, None, &mut ids,
            )
            .ok()
        }),
    }
}

/// What the check planned for one run: its chance, history and quality.
pub(super) fn planned(checked: &TailorChecked) -> &Planned {
    match checked {
        TailorChecked::Process(process) => &process.planned,
        TailorChecked::Make(made) => &made.planned,
    }
}

/// "Common Fine Plied Linen Thread".
pub(super) fn product_name(item: &Item) -> String {
    let quality = item.quality.map_or(String::new(), |q| format!("{q:?} "));
    format!("{quality}{}", item.name())
}

/// "Chance 87.5%".
pub(super) fn chance_words(chance: u32) -> String {
    let whole = chance / (CERTAIN / 100);
    let tenths = chance % (CERTAIN / 100) / (CERTAIN / 1000);
    match tenths {
        0 => format!("Chance {whole}%"),
        tenths => format!("Chance {whole}.{tenths}%"),
    }
}

/// What a design takes: "Cut out with the Shears and sewn with the Needle
/// and thread; quilted in layers; a Vat after dyes it, or bathes it in a
/// potion last."
pub(super) fn needs_words(draft: &Draft) -> String {
    let Some(product) = Product::of(draft.kind, draft.request.construction) else {
        return "Tailoring can't make that.".to_owned();
    };
    let mut words =
        "Cut out of cloth with the Shears and sewn with the Needle and thread".to_owned();
    if product.padded {
        words.push_str("; quilted in layers");
    }
    if product.narrow {
        words.push_str("; a narrow band will do");
    }
    words.push_str("; a heated Vat after dyes it, or bathes it in a potion last.");
    words
}

/// The colour a run fills the steps with at its end: madder red.
pub(super) const GLOW: Color = Color::srgb(0.68, 0.22, 0.2);
