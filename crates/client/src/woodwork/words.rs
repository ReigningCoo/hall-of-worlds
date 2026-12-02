//! The panel's words, and what one run makes as an item to show: the
//! pieces a log or piece is processed into, or the finished item a plan
//! makes at its least quality (`craft_panel::output_item`, rolled as the
//! server rolls it), its chance, and why a row can't be run.

use bevy::prelude::*;
use shared::craft::CERTAIN;
use shared::id::{Id, stand_ins};
use shared::item::{Inventory, Item, ItemKind};
use shared::woodwork::{
    MakeRefused, ProcessRefused, Product, WoodChecked, WoodRefused, process, wood_of,
};

use super::order::Unready;
use crate::craft_panel::output_item;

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
            let wood = checked.parts.first().and_then(wood_of);
            let quality = checked.planned.quality;
            let item = output_item(
                (None, wood),
                &checked.draft,
                (true, quality),
                (carried.creature, Id::stand_in(0)),
            )?;
            Some((item, checked.product.batch))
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
    let product = Product::of(kind)?;
    let parts: Vec<&str> = product.parts.iter().map(|blank| blank.word()).collect();
    let tools: Vec<&str> = product.tools.iter().map(|tool| tool.name()).collect();
    let mut words = format!("Takes {}; needs {}", parts.join(" and "), list(&tools));
    if product.bends {
        words.push_str("; bent at a lit fire with the Mallet");
    }
    words.push('.');
    Some(words)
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
        MakeRefused::TooLittle(_) => "A piece of wood is too small.",
        MakeRefused::Head => "Only Blunt and Fire heads are made of wood.",
        MakeRefused::Toast => "Only a cask is toasted.",
        MakeRefused::Finish => "Only oil or a potion finishes wood.",
    }
}
