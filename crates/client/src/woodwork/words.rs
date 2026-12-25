//! The panel's words, and what one run makes as an item to show: the
//! pieces a log or piece is processed into, or the finished item a plan
//! makes at its least quality (`woodwork::make`, as the server makes it: in
//! its wood, with its metal parts, finish and toast), its chance, and why a
//! row can't be run.

use bevy::prelude::*;
use shared::craft::CERTAIN;
use shared::id::stand_ins;
use shared::item::{Inventory, Item, ItemKind};
use shared::woodwork::{
    Fit, MakeRefused, ProcessRefused, Product, WoodChecked, WoodRefused, make, part_uses, process,
};

use super::order::Unready;

/// What one run makes, to show: an item and how many.
pub(super) fn product_item(
    checked: &WoodChecked,
    carried: &Inventory,
    today: u64,
) -> Option<(Item, u32)> {
    match checked {
        WoodChecked::Process(checked) => {
            let mut ids = stand_ins();
            let made = process(
                checked.processing,
                &checked.input,
                checked.root,
                today,
                None,
                &mut ids,
            )?;
            let count = made.pieces.len() as u32;
            made.pieces.into_iter().next().map(|piece| (piece, count))
        }
        WoodChecked::Make(checked) => {
            let (product, rolls) = (checked.product, checked.rolls);
            let made = checked.with_making(|making| {
                let uses = part_uses(making, product, rolls).ok()?;
                let planned = &checked.planned;
                let history = planned.history.clone();
                let (wearer, ids) = (carried.creature, &mut stand_ins());
                make(
                    making,
                    product,
                    &uses,
                    history,
                    planned.quality,
                    wearer,
                    rolls,
                    None,
                    ids,
                )
                .ok()
            })?;
            Some((made.item, product.batch))
        }
    }
}

/// "5 × Common Oak Plank", "Common Self Bow".
pub(super) fn product_name((item, count): (&Item, u32)) -> String {
    let quality = item.quality.map_or(String::new(), |q| format!("{q:?} "));
    match count {
        1 => format!("{quality}{}", item.name()),
        count => format!("{count} × {quality}{}", item.name()),
    }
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

/// What a plan's kind takes: "Takes a Stave and a Plank; needs Drawknife,
/// Chisel and Mallet; bent at a fire."
pub(super) fn needs_words(kind: ItemKind) -> Option<String> {
    let product = Product::of(kind).or_else(|| Product::for_making(kind, true))?;
    let mut parts: Vec<&str> = product.parts.iter().map(|blank| blank.word()).collect();
    parts.extend(product.metal.iter().map(|&fit| fit_word(fit)));
    let tools: Vec<&str> = product.tools.iter().map(|tool| tool.name()).collect();
    let mut words = format!("Takes {}; needs {}", parts.join(" and "), list(&tools));
    if product.built_of_pieces() {
        words.push_str("; more pieces like them, carried or lying in reach, are used as needed");
    }
    if product.bends {
        words.push_str("; bent at a lit fire with the Mallet");
    }
    let extras: Vec<&str> = product.extras.iter().map(|&fit| fit_word(fit)).collect();
    if !extras.is_empty() {
        words.push_str(&format!("; may be fitted with {}", or_list(&extras)));
    }
    if let Some(fitted) = Product::for_making(kind, true).filter(|f| !std::ptr::eq(*f, product)) {
        let metal: Vec<&str> = fitted.metal.iter().map(|&fit| fit_word(fit)).collect();
        let metal = metal
            .into_iter()
            .chain(fitted.extras.iter().map(|&fit| fit_word(fit)));
        words.push_str(&format!(
            "; or with Smithing's {}",
            or_list(&metal.collect::<Vec<_>>())
        ));
    }
    words.push('.');
    Some(words)
}

/// A metal part's word, as a box takes it.
fn fit_word(fit: Fit) -> &'static str {
    match fit {
        Fit::Arrowheads => "Arrowheads",
        Fit::BoltHeads => "Bolt Heads",
        Fit::Hoops => "Cask Hoops",
        Fit::Prod => "a Crossbow Prod",
        Fit::Head => "a Weapon Head",
        Fit::Fitting(fitting) => fitting.name(),
    }
}

/// "A, B or C".
fn or_list(names: &[&str]) -> String {
    match names {
        [rest @ .., last] if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => list(names),
    }
}

/// "A, B and C".
fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The colour a run fills the steps with at its end: a warm wood.
pub(super) const WOOD: Color = Color::srgb(0.55, 0.38, 0.2);

/// Why a row can't be run, in words.
pub(super) fn unready_words(why: Unready) -> &'static str {
    match why {
        Unready::NoSteps => "Add a step.",
        Unready::NoWood => "Put a log or piece of wood in a box, or use a plan from the Plans tab.",
        Unready::Refused(why) => refused_words(why),
    }
}

fn refused_words(why: WoodRefused) -> &'static str {
    match why {
        WoodRefused::Steps => {
            "Processing a log or piece is one step: a Saw, a Froe or a Drawknife."
        }
        WoodRefused::NoTool(shared::woodwork::Tool::Lathe) => {
            "The Lathe works only at a Workbench."
        }
        WoodRefused::NoTool(_) => "A tool in the row isn't to hand (outlined in red).",
        WoodRefused::NotCarried => "Something in a box is neither carried nor in reach.",
        WoodRefused::Finish => "Only oil or a potion finishes wood.",
        WoodRefused::Process(ProcessRefused::NotProcessing) => {
            "With no plan, only a Saw, a Froe or a Drawknife processes wood."
        }
        WoodRefused::Process(ProcessRefused::WrongInput) => {
            "A Saw or Froe takes a log; a Drawknife a stave or billet."
        }
        WoodRefused::Make(why) => make_words(why),
    }
}

fn make_words(why: MakeRefused) -> &'static str {
    match why {
        MakeRefused::NotMade => "Woodwork can't make that yet.",
        MakeRefused::DraftUnfit => "The plan asks for what can't be made.",
        MakeRefused::LatheAwayFromBench => "The Lathe works only at a Workbench.",
        MakeRefused::MissingTool(_) => "The row lacks a tool this needs.",
        MakeRefused::NeedsFire => "This needs a lit fire faced: a campfire, hearth or fireplace.",
        MakeRefused::PartCount => "Not as many pieces of wood as it takes.",
        MakeRefused::WrongPart(_) => "A piece of wood isn't the blank this takes.",
        MakeRefused::TooLittle(_) => {
            "Not enough wood: a piece is too small, or more pieces like it are needed."
        }
        MakeRefused::Head => "Only Blunt and Fire heads are made of wood; fit metal arrowheads.",
        MakeRefused::MetalCount => "Not as many metal parts as it takes, or too few heads.",
        MakeRefused::WrongMetal(_) => {
            "A metal part isn't one this takes, or doesn't suit the plan."
        }
        MakeRefused::Toast => "Only a cask is toasted.",
        MakeRefused::Finish => "Only oil or a potion finishes wood.",
    }
}
