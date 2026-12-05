//! What one run makes as an item to show, as the server makes it at the
//! least quality: the Greenware a forming gives (`pottery::form`), or the
//! fired pot with its glaze (`pottery::fire`); its name, its chance, and
//! what a form takes.

use bevy::prelude::*;
use shared::craft::{CERTAIN, Draft, Planned};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::Item;
use shared::lang::{Args, Lang};
use shared::pottery::{PotChecked, Product, clay_use, fire, form};

use crate::common::written;

/// The stand-in id what a run makes is shown under.
const SHOWN: u64 = 0x1EA7_3000;

/// What one run makes, to show.
pub(super) fn product_item(checked: &PotChecked, wearer: CreatureKind) -> Option<Item> {
    let planned = checked.planned();
    let quality = planned.quality;
    let parts = checked.parts();
    match checked {
        PotChecked::Form { .. } => parts.with_forming(|forming| {
            let work_piece = Id::stand_in(SHOWN);
            let used = clay_use(forming, work_piece).ok()?;
            let history = planned.history.clone();
            form(forming, used, history, quality, work_piece, None).ok()
        }),
        PotChecked::Fire { .. } => {
            let mut ids = stand_ins();
            parts.with_firing(|firing| fire(firing, quality, wearer, None, &mut ids).ok())
        }
    }
}

/// What the check planned for one run: its chance, history and quality.
pub(super) fn planned(checked: &PotChecked) -> &Planned {
    checked.planned()
}

/// "Common Stoneware Jug".
pub(super) fn product_name(item: &Item) -> String {
    let quality = item.quality.map_or(String::new(), |q| format!("{q:?} "));
    format!("{quality}{}", item.name())
}

/// "Chance 87.5%".
pub(super) fn chance_words(chance: u32, lang: &Lang) -> String {
    // Skill past certain shows as certain, never over 100%.
    let chance = chance.min(CERTAIN);
    let whole = chance / (CERTAIN / 100);
    let tenths = chance % (CERTAIN / 100) / (CERTAIN / 1000);
    let percent = match tenths {
        0 => format!("{whole}"),
        tenths => format!("{whole}.{tenths}"),
    };
    written(lang.render("pottery-chance", &Args::new().text("percent", percent)))
}

/// What a form takes: thrown (and turned), then fired, glazed or not.
pub(super) fn needs_words(draft: &Draft, lang: &Lang) -> String {
    let Some(product) = Product::of(draft) else {
        return written(lang.render("pottery-not-made", &Args::new()));
    };
    let yes = |on: bool| if on { "yes" } else { "no" };
    let args = Args::new()
        .text("turned", yes(product.turned))
        .text("refractory", yes(product.refractory))
        .text("vessel", yes(product.holds_liquid()));
    written(lang.render("pottery-needs", &args))
}

/// The colour a run fills the steps with at its end: fired clay.
pub(super) const GLOW: Color = Color::srgb(0.72, 0.4, 0.25);
