//! What one run makes as an item to show, as the server makes it at the
//! least quality: the leather a tanned hide gives (`Soaking::leather`), or
//! the finished goods (`leatherwork::make`); its name, its chance, and what
//! a template takes.

use bevy::prelude::*;
use shared::craft::{CERTAIN, Draft, Planned};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::Item;
use shared::leatherwork::{LeatherChecked, Product, Tool, make, part_uses};
use shared::tanning::Soaking;

/// The stand-in id what a run makes is shown under.
const SHOWN: u64 = 0x1EA7_1000;

/// What one run makes, to show.
pub(super) fn product_item(checked: &LeatherChecked, wearer: CreatureKind) -> Option<Item> {
    let quality = planned(checked).quality;
    let mut ids = stand_ins();
    match checked {
        LeatherChecked::Tan(tan) => {
            let soaking = Soaking::start(&tan.checked, Some(quality), 0);
            let mut pieces = soaking.leather(None, || Id::stand_in(SHOWN));
            (!pieces.is_empty()).then(|| pieces.swap_remove(0))
        }
        LeatherChecked::Make(made) => made.with_making(|making| {
            let work_piece = Id::stand_in(SHOWN);
            let uses = part_uses(making, made.product, work_piece).ok()?;
            let history = made.planned.history.clone();
            let product = made.product;
            let made = (history, quality, wearer, work_piece);
            make(
                making, product, &uses, made.0, made.1, made.2, made.3, None, &mut ids,
            )
            .ok()
        }),
    }
}

/// What the check planned for one run: its chance, history and quality.
pub(super) fn planned(checked: &LeatherChecked) -> &Planned {
    match checked {
        LeatherChecked::Tan(tan) => &tan.planned,
        LeatherChecked::Make(made) => &made.planned,
    }
}

/// "Common Cow Leather".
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

/// What a template takes: "Made with the Round Knife, Awl and Last; sewn
/// with thread or a sinew; one buckle; may be hardened in hot water at the
/// Last."
pub(super) fn needs_words(draft: &Draft) -> String {
    let Some(product) = Product::of(draft.kind, draft.request.construction) else {
        return "Leatherwork can't make that.".to_owned();
    };
    let mut words = format!("Made with the {}", tools(product.tools));
    if product.sewn {
        words.push_str("; sewn with thread or a sinew");
    } else {
        words.push_str("; cut, not sewn");
    }
    match product.buckles {
        0 => {}
        1 => words.push_str("; one buckle"),
        n => words.push_str(&format!("; {n} buckles")),
    }
    if product.riveted {
        words.push_str("; riveted");
    }
    if product.moulded {
        words.push_str("; may be hardened in hot water at the Last");
    }
    if product.batch > 1 {
        words.push_str(&format!("; {} a run", product.batch));
    }
    words.push('.');
    words
}

/// "Round Knife, Awl and Last".
fn tools(tools: &[Tool]) -> String {
    let names: Vec<&str> = tools.iter().map(|tool| tool.name()).collect();
    match &names[..] {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The colour a run fills the steps with at its end: tanned leather.
pub(super) const GLOW: Color = Color::srgb(0.62, 0.38, 0.2);
