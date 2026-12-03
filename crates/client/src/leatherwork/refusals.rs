//! Why a row can't be run, in words: the panel's own reasons and every
//! refusal of the leatherwork and tanning rules (`LeatherRefused`,
//! `MakeRefused`, `TanRefused`).

use shared::leatherwork::{LeatherRefused, MakeRefused};
use shared::tanning::{Agent, TanRefused};

use super::order::Unready;

/// Why a row can't be run, in words.
pub(super) fn unready_words(why: Unready) -> String {
    match why {
        Unready::NoSteps => "Add a step.".to_owned(),
        Unready::VatAlone => "The Vat tans alone: take the tools off the row.".to_owned(),
        Unready::NoHide => "Put a hide in a box under the Vat.".to_owned(),
        Unready::NoTemplate => {
            "Use a template from the Templates tab; or add the Vat to tan a hide.".to_owned()
        }
        Unready::NoWorld => "Waiting for the world.".to_owned(),
        Unready::Refused(why) => order_words(why),
    }
}

fn order_words(why: LeatherRefused) -> String {
    match why {
        LeatherRefused::Steps => "The Vat tans alone; tools make things.".to_owned(),
        LeatherRefused::NoTool(tool) => {
            format!("The {} isn't to hand (outlined in red).", tool.name())
        }
        LeatherRefused::NotCarried => "Something in a box isn't carried.".to_owned(),
        LeatherRefused::NoTannery => {
            "Tanning needs a Tannery: face one, or be in a town with a leatherworker.".to_owned()
        }
        LeatherRefused::VatFull => "The Vat is full: take out what is ready first.".to_owned(),
        LeatherRefused::Water => "Hot water is a bottle of fresh water.".to_owned(),
        LeatherRefused::Finish => "A finish is a bottle of oil or a potion.".to_owned(),
        LeatherRefused::Tan(why) => tan_words(why),
        LeatherRefused::Make(why) => make_words(why).to_owned(),
    }
}

fn tan_words(why: TanRefused) -> String {
    match why {
        TanRefused::NotHide => "That isn't a hide to tan.".to_owned(),
        TanRefused::Rotten => "The hide has rotted: tan hides soon after taking them.".to_owned(),
        TanRefused::NotAgent(at) => format!("Box {} holds nothing that tans.", at + 2),
        TanRefused::Mixture => "That mixture tans nothing: bark alone; alum, salt, flour and \
            egg; a brain or oil; alum on a pelt; or ash (Parchment only with ash)."
            .to_owned(),
        TanRefused::NotPelt => "Alum alone keeps the hair: only on a pelt.".to_owned(),
        TanRefused::TooLittle(agent) => {
            format!("Too little {} for the hide.", agent_name(agent))
        }
    }
}

/// An agent's name in a sentence.
fn agent_name(agent: Agent) -> &'static str {
    match agent {
        Agent::Tanbark => "tanbark",
        Agent::Alum => "alum",
        Agent::Salt => "salt",
        Agent::Flour => "flour",
        Agent::Egg => "egg",
        Agent::Brain => "brain",
        Agent::Oil => "oil or fat",
        Agent::Ash => "ash",
    }
}

fn make_words(why: MakeRefused) -> &'static str {
    match why {
        MakeRefused::NotMade => "Leatherwork can't make that.",
        MakeRefused::DraftUnfit => "The template asks for what can't be made.",
        MakeRefused::MissingTool(_) => {
            "The row lacks a tool this needs: see what the template takes."
        }
        MakeRefused::NoLeather => "Put leather in a box.",
        MakeRefused::NotLeather(_) => "Only leather goes in as what it is made of.",
        MakeRefused::MixedLeather => "The pieces must all be of one leather.",
        MakeRefused::TooLittle(_) => "Too little leather for it.",
        MakeRefused::WrongLeather => "It can't be made of this leather.",
        MakeRefused::Thread => {
            "Sewn things need thread or a sinew (enough of it); cut ones take none."
        }
        MakeRefused::Buckles => "It takes exactly its buckles, and nothing else of metal.",
        MakeRefused::Rivets => "Too few rivets, or rivets where none go.",
        MakeRefused::Hardening => {
            "Hot water needs the Last, something moulded, and vegetable-tanned Leather."
        }
        MakeRefused::Finish => "A finish is oil or a potion, and needs the Stamps.",
    }
}
