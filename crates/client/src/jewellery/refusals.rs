//! Why a process can't be run, in words: the panel's own reasons and every
//! refusal of the jewellery rules (`JewelOrderRefused`, `JewelRefused`).

use shared::item_form::Refused;
use shared::jewellery::{JewelOrderRefused, JewelRefused, Tool};

use super::order::Unready;

/// Why a process can't be run, in words.
pub(super) fn unready_words(why: Unready) -> String {
    match why {
        Unready::NoSteps => "Add a step.".to_owned(),
        Unready::Refused(why) => order_words(why),
    }
}

fn order_words(why: JewelOrderRefused) -> String {
    match why {
        JewelOrderRefused::NoTool(Tool::Lap) => {
            "The Lap is a Lapidary Wheel's: face one, or work in a town with a Gem Cutter."
                .to_owned()
        }
        JewelOrderRefused::NoTool(tool) => {
            format!("The {} isn't to hand (outlined in red).", tool.name())
        }
        JewelOrderRefused::NotCarried => "Something in a box isn't carried.".to_owned(),
        JewelOrderRefused::NoAbrasive => {
            "The abrasive is neither carried nor in the wheel's storage.".to_owned()
        }
        JewelOrderRefused::Potion => "The Burnisher's bath is a bottle of a potion.".to_owned(),
        JewelOrderRefused::Work(why) => work_words(why),
    }
}

fn work_words(why: JewelRefused) -> String {
    let words = match why {
        JewelRefused::NoSteps => "Add a step.",
        JewelRefused::NeedsDesign => {
            "Making a ring or necklace needs a design from the Designs tab; with none, \
            put a rough gem in the Lap's row, or a ring or necklace before a Burnisher."
        }
        JewelRefused::NotMade => "Jewellery makes only rings and necklaces.",
        JewelRefused::DraftUnfit => "The design asks for what can't be made.",
        JewelRefused::Rows => {
            "After the join only top row steps; one join, with something in both rows."
        }
        JewelRefused::NeedsLapidary => {
            "The Lap is a Lapidary Wheel's: face one, or work in a town with a Gem Cutter."
        }
        JewelRefused::NoHeat(Tool::Crucible) => {
            "The Crucible needs a furnace: a lit Jeweller's Bench, a lit Forge, or a town's."
        }
        JewelRefused::NoHeat(_) => {
            "The Blowpipe needs a flame: a lit fire faced, a campfire by the bench, or a town."
        }
        JewelRefused::Top => "Put what the top row works in its first step's box.",
        JewelRefused::Bottom => "The bottom row works an ingot, a mount or a charm.",
        JewelRefused::MissingTool(tool) => return format!("It needs the {} too.", tool.name()),
        JewelRefused::NotHere(tool) => {
            return format!("The {} has nothing to do where it stands.", tool.name());
        }
        JewelRefused::Patterned => "Cast an ingot of one metal, not a pattern-welded one.",
        JewelRefused::Reworked(tool) => {
            return format!(
                "The {} has already worked this blank: finish it instead.",
                tool.name()
            );
        }
        JewelRefused::CrucibleFirst => "Casting an ingot starts at the Crucible.",
        JewelRefused::Abrasive => "The Lap needs an abrasive (enough of it) in its box.",
        JewelRefused::TooHard => "The abrasive is softer than the stone: Diamond Dust cuts all.",
        JewelRefused::NoCut => "Choose a cut for the Lap.",
        JewelRefused::MissingPart => "The design needs a part not made yet.",
        JewelRefused::MixedMetals => "Both rows must be of one metal.",
        JewelRefused::TooLittleMetal => "Too little metal for it.",
        JewelRefused::NotCut(at) => return format!("Stone {} isn't cut yet.", at + 1),
        JewelRefused::TooManyGems => "More stones than settings to hold them.",
        JewelRefused::Potion => "A potion only at a Burnisher as the last step.",
        JewelRefused::Request(why) => return request_words(why),
    };
    words.to_owned()
}

/// "The design's band width can't be kept to with these tools and metal."
fn request_words(Refused(field): Refused) -> String {
    let name = crate::craft_panel::ui_name(field).replace('_', " ");
    format!("The design's {name} can't be kept to with these tools and metal.")
}
