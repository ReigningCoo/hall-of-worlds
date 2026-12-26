//! Why a row can't be run, in words: the panel's own reasons and every
//! refusal of the smithing rules (`OrderRefused`, `SmithRefused`,
//! `AlloyRefused`).

use shared::smithing::{AlloyRefused, HiltRefused, OrderRefused, SmithRefused, Step};

use super::order::Unready;

/// Why a row can't be run, in words.
pub(super) fn unready_words(why: Unready) -> String {
    match why {
        Unready::NoSteps => "Add a step.".to_owned(),
        Unready::NoMetal => "Put an ingot, or a blank to finish, in a box.".to_owned(),
        Unready::NoWork => "Use a pattern from the Patterns tab; or, with no pattern, add \
            Weld and fold to weld two ingots, or Found to alloy them."
            .to_owned(),
        Unready::NeedsTwo => "Welding takes two ingots in the boxes.".to_owned(),
        Unready::Refused(why) => order_words(why),
    }
}

fn order_words(why: OrderRefused) -> String {
    match why {
        OrderRefused::NoTool(step) => format!(
            "{} needs its tools to hand (outlined in red): {}.",
            step.name(),
            tools(step)
        ),
        OrderRefused::NoHammer => "Hot steps need a smith's hammer carried.".to_owned(),
        OrderRefused::NoTongs => "Hot steps need tongs carried.".to_owned(),
        OrderRefused::NotCarried => "Something in a box isn't carried.".to_owned(),
        OrderRefused::QuenchLiquid => "That bottle holds nothing to quench in.".to_owned(),
        OrderRefused::TooLittle => "The ingot is too small for this.".to_owned(),
        OrderRefused::KeyToCopy => {
            "A key is filed to a carried key, put in a box; only a key takes one.".to_owned()
        }
        OrderRefused::Alloy(why) => alloy_words(why).to_owned(),
        OrderRefused::Hilt(why) => hilt_words(why).to_owned(),
        OrderRefused::Smith(why) => smith_words(why),
    }
}

/// Why what is given at Fit can't be fitted, in words.
fn hilt_words(why: HiltRefused) -> &'static str {
    match why {
        HiltRefused::NoFit => "Wood, leather and rivets go in at Fit: add a Fit step.",
        HiltRefused::NoHandle => "This has no handle to fit wood or leather to.",
        HiltRefused::NotWood => "A handle's wood is a plank.",
        HiltRefused::NotLeather => "That isn't leather (or cloth, for scales' backing).",
        HiltRefused::TooLittle => "Too little wood, leather, straps or rivets for it.",
        HiltRefused::NeedsStraps => {
            "At Fit plate needs straps and rivets, scales a backing of leather or cloth and \
            rivets, lamellae and ring mail leather."
        }
        HiltRefused::NotRivets => "Those aren't rivets.",
        HiltRefused::NotStraps => "Plate takes straps, made by a leatherworker.",
        HiltRefused::Unused => "This doesn't take that at Fit.",
        HiltRefused::Backing => "Scales of this style aren't backed with that.",
    }
}

/// "Anvil, Swage Block", the tools a step needs, by name.
fn tools(step: Step) -> String {
    let names: Vec<&str> = step.tools().iter().map(|kind| kind.def().name).collect();
    names.join(", ")
}

fn smith_words(why: SmithRefused) -> String {
    match why {
        SmithRefused::NoSteps => "Add a step.".to_owned(),
        SmithRefused::NotMade => "Smithing can't make that yet.".to_owned(),
        SmithRefused::DraftUnfit => "The pattern asks for what can't be made.".to_owned(),
        SmithRefused::NotIngot => "That isn't a plain ingot of a metal.".to_owned(),
        SmithRefused::OnlyScales => "Dragon scales only make scale armour.".to_owned(),
        SmithRefused::WrongMetal => "It isn't made of that metal.".to_owned(),
        SmithRefused::WrongPiece => "The blank isn't one this pattern finishes.".to_owned(),
        SmithRefused::BlankTooSmall => {
            "The blank holds too little metal for this: it was shaped for something lighter."
                .to_owned()
        }
        SmithRefused::TooLittleStronger => {
            "At least a quarter of a weld must be the stronger metal.".to_owned()
        }
        SmithRefused::MissingStep(step) => format!("This needs a {} step.", step.name()),
        SmithRefused::StepNotHere(step) => format!("{} has no place here.", step.name()),
        SmithRefused::NeedsForge(step) => {
            format!("{} is hot work: it needs a lit forge.", step.name())
        }
        SmithRefused::NeedsAlwaysLit => {
            "Adamantine needs a forge that is always lit: a castle's, a fort's or a town's."
                .to_owned()
        }
        SmithRefused::ToolTooPoor(step) => {
            format!("This metal needs better tools for {}.", step.name())
        }
        SmithRefused::TooBigForSmallAnvil => {
            "Too much metal for the Small Anvil: over 500 g needs a Forge's anvil.".to_owned()
        }
        SmithRefused::CannotHarden => {
            "This metal doesn't harden by quenching: take Harden out.".to_owned()
        }
        SmithRefused::Quench => {
            "Harden needs a bottle to quench in, and a bottle needs Harden.".to_owned()
        }
        SmithRefused::FitBeforeHarden => {
            "Quench first, then fit: put Harden before Fit.".to_owned()
        }
        SmithRefused::Cracks(at) => format!(
            "Step {} would crack it, worked cold too long: put a hot step before it.",
            at + 1
        ),
    }
}

fn alloy_words(why: AlloyRefused) -> &'static str {
    match why {
        AlloyRefused::NoAlloy => {
            "These don't alloy: copper with tin or zinc, or iron with kindling for steel."
        }
        AlloyRefused::TooLittle => "Too little of the second metal for the alloy.",
        AlloyRefused::TooMuch => "Too much of the second metal: it wouldn't be the alloy.",
        AlloyRefused::Kindling => "Not enough kindling for steel.",
    }
}
