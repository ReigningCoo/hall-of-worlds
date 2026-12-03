//! What one run makes as an item to show, as the server makes it at the
//! least quality: the blank an ingot is shaped into (`smithing::shaped`),
//! the finished item (`smithing::completed`), a pattern-welded ingot or an
//! alloy's; its name, its chance, and what a pattern takes.

use bevy::prelude::*;
use shared::craft::{CERTAIN, Draft, finish_seed};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::{Item, Quality};
use shared::smithing::{
    Blank, SmithChecked, SmithInputs, Step, alloy_ingot, backed, blank_grams, completed, filed_to,
    hilted, ingot_of, patterned, product_grams, shaped, steps_of, weld_ingot,
};

/// The stand-in id what a run makes is shown under.
const SHOWN: u64 = 0x5317_0000;

/// What one run makes, to show.
pub(super) fn product_item(checked: &SmithChecked, wearer: CreatureKind) -> Option<Item> {
    let quality = checked.planned.quality;
    let id = Id::stand_in(SHOWN);
    let steps = steps_of(&checked.steps);
    match &checked.inputs {
        SmithInputs::Shape {
            ingot,
            draft,
            blank,
            metal,
        } => {
            let seed = finish_seed(Id::stand_in(0));
            let grams = blank_grams(*blank, product_grams(draft, *metal, seed)?);
            let materials = ingot.quality.unwrap_or(Quality::Common);
            let history = checked.planned.history.clone();
            let made = (history, materials, quality);
            let mut piece = shaped(draft, *metal, grams, made, id, None);
            patterned(&mut piece, ingot);
            Some(piece)
        }
        SmithInputs::Finish {
            piece,
            draft,
            quench,
            lock,
            hilt,
        } => {
            let quench = quench.as_ref().map(|(liquid, _)| liquid);
            let mut ids = stand_ins();
            let made = completed(
                piece,
                draft,
                &steps,
                quench,
                quality,
                wearer,
                (id, None),
                &mut ids,
            );
            let mut made = made.ok()?;
            if let Some(lock) = lock {
                filed_to(&mut made, *lock);
            }
            hilted(&mut made, hilt.of);
            if let Some(backing) = hilt.backing {
                backed(&mut made, backing);
            }
            Some(made)
        }
        SmithInputs::Weld { a, b, folds } => {
            let (a, b) = (ingot_of(a)?, ingot_of(b)?);
            Some(weld_ingot(a, b, (&steps, *folds), quality, id, None))
        }
        SmithInputs::Alloy { a, b, metal, .. } => {
            let second = b.as_ref().and_then(ingot_of).map_or(0, |(_, grams)| grams);
            let grams = ingot_of(a)?.1 + second;
            Some(alloy_ingot(*metal, grams, quality, id, None))
        }
    }
}

/// "Common Iron Longsword".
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

/// What a pattern takes: "An ingot is shaped by Forge and Swage into a
/// Blade blank, then finished by Sharpen and Fit (Harden and Finish may be
/// added)."
pub(super) fn needs_words(draft: &Draft) -> Option<String> {
    let blank = Blank::for_draft(draft)?;
    let route = blank.route();
    let mut words = format!("An ingot is shaped by {}", list(route.shape));
    if !route.shape_or.is_empty() {
        words.push_str(&format!(" (or {})", list(route.shape_or)));
    }
    words.push_str(&format!(" into a {} blank", blank.word()));
    match route.finish {
        [] => words.push_str(", then finished"),
        finish => words.push_str(&format!(", then finished by {}", list(finish))),
    }
    if !route.finish_may.is_empty() {
        words.push_str(&format!(" ({} may be added)", list_or(route.finish_may)));
    }
    words.push('.');
    Some(words)
}

/// "A, B and C".
fn list(steps: &[Step]) -> String {
    joined(steps, "and")
}

/// "A, B or C".
fn list_or(steps: &[Step]) -> String {
    joined(steps, "or")
}

fn joined(steps: &[Step], last_word: &str) -> String {
    let names: Vec<&str> = steps.iter().map(|step| step.name()).collect();
    match &names[..] {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} {last_word} {last}", rest.join(", ")),
    }
}

/// The colour a run fills the steps with at its end: glowing iron.
pub(super) const GLOW: Color = Color::srgb(0.85, 0.42, 0.16);
