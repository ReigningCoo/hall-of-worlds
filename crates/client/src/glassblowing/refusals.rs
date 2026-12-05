//! Why a row can't be run, in words: the panel's own reasons and every
//! refusal of the glassblowing rules (`GlassOrderRefused`, `MeltRefused`,
//! `BlowRefused`).

use shared::glassblowing::{BlowRefused, GlassOrderRefused, MeltRefused, Tool};

use super::order::Unready;

/// Why a row can't be run, in words.
pub(super) fn unready_words(why: Unready) -> String {
    match why {
        Unready::NoSteps => "Add a step.".to_owned(),
        Unready::PotAlone => {
            "The Glass Pot melts alone: take the other tools off the row.".to_owned()
        }
        Unready::NoForm => {
            "Use a form from the Forms tab; or put the Glass Pot alone on the row to melt glass."
                .to_owned()
        }
        Unready::MeltOnly => {
            "Sand, Lime, a flux and a colourant go in with the Glass Pot, not when blowing."
                .to_owned()
        }
        Unready::OneGlass => "Put one piece of glass in a box to gather from.".to_owned(),
        Unready::Refused(why) => order_words(why),
    }
}

fn order_words(why: GlassOrderRefused) -> String {
    match why {
        GlassOrderRefused::NoTool(Tool::Lehr) => {
            "The Lehr is a Glass Furnace's: face one, or work in a town with a Glassworks."
                .to_owned()
        }
        GlassOrderRefused::NoTool(tool) => {
            format!("The {} isn't to hand (outlined in red).", tool.name())
        }
        GlassOrderRefused::NotCarried => {
            "Something in a box isn't carried, or too little Sand or Lime is.".to_owned()
        }
        GlassOrderRefused::Melt(why) => melt_words(why).to_owned(),
        GlassOrderRefused::Blow(why) => blow_words(why).to_owned(),
    }
}

/// No furnace, for both.
const NO_FURNACE: &str = "Glass is only worked at a lit Glass Furnace (lit by Make Campfire \
    and fed with kindling), or in a town with a Glassworks.";

fn melt_words(why: MeltRefused) -> &'static str {
    match why {
        MeltRefused::NoFurnace => NO_FURNACE,
        MeltRefused::Empty => "Put Sand, or glass to melt down, in a box.",
        MeltRefused::NoFlux => {
            "Sand needs a flux: Ash for green glass, Soda for clear, \
            a Lead ingot for crystal."
        }
        MeltRefused::FluxWithoutSand => "A flux needs Sand to melt.",
        MeltRefused::TooLittleFlux => {
            "Too little flux for the Sand: 25 Ash, one Soda or \
            500 g of lead for each Sand."
        }
        MeltRefused::WrongCullet => {
            "Cullet is glass; glass of several colours needs a \
            batch of Sand to melt with."
        }
        MeltRefused::WrongColourant => {
            "A colourant's box takes a colourant, or a Gold \
            ingot for ruby."
        }
        MeltRefused::TooLittleColourant => {
            "Too little colourant: one for each kilogram \
            of glass."
        }
        MeltRefused::RubyNeedsLead => {
            "Gold strikes ruby only in lead glass: melt it with \
            a Lead ingot."
        }
    }
}

fn blow_words(why: BlowRefused) -> &'static str {
    match why {
        BlowRefused::NotMade => "Glass can't make that.",
        BlowRefused::DraftUnfit => "The form asks for what can't be made.",
        BlowRefused::NotGlass => "The form asks for another material than glass.",
        BlowRefused::NoFurnace => NO_FURNACE,
        BlowRefused::Order => {
            "The steps go Blowing Iron, Jacks, Pontil, Lehr, each once, \
            with no Glass Pot."
        }
        BlowRefused::MissingTool(Tool::Jacks) => {
            "The row needs the Jacks, unless blown into a mould."
        }
        BlowRefused::MissingTool(Tool::Pontil) => "This is finished on the Pontil: add it.",
        BlowRefused::MissingTool(_) => "The row needs the Blowing Iron.",
        BlowRefused::WrongGlass => "Blow from a piece of glass of a known colour.",
        BlowRefused::TooLittle => "Too little glass in the piece for it.",
    }
}
