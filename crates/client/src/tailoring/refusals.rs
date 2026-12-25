//! Why a row can't be run, in words: the panel's own reasons and every
//! refusal of the tailoring rules (`TailorRefused`, `ProcessRefused`,
//! `MakeRefused`).

use shared::tailoring::{MakeRefused, ProcessRefused, TailorRefused};

use super::order::Unready;

/// Why a row can't be run, in words.
pub(super) fn unready_words(why: Unready) -> String {
    match why {
        Unready::NoSteps => "Add a step.".to_owned(),
        Unready::NoInput => "Put fibre, thread or cloth in a box under the steps; or use a \
            design from the Designs tab."
            .to_owned(),
        Unready::Refused(why) => order_words(why),
    }
}

fn order_words(why: TailorRefused) -> String {
    match why {
        TailorRefused::NoTool(tool) => {
            format!("The {} isn't to hand (outlined in red).", tool.name())
        }
        TailorRefused::NotCarried => "Something in a box isn't carried.".to_owned(),
        TailorRefused::Water => "The Vat's water is a bottle of fresh water.".to_owned(),
        TailorRefused::Potion => "A bath to finish in is a bottle of a potion.".to_owned(),
        TailorRefused::Process(why) => process_words(why),
        TailorRefused::Make(why) => make_words(why).to_owned(),
    }
}

fn process_words(why: ProcessRefused) -> String {
    match why {
        ProcessRefused::NoSteps => "Add a step.".to_owned(),
        ProcessRefused::NoInput => "Put fibre, thread or cloth in a box.".to_owned(),
        ProcessRefused::NotStock(at) => format!("Box {} isn't fibre, thread or cloth.", at + 1),
        ProcessRefused::Mixed => "The pieces must all be alike (a loom's thread may differ in \
            colour)."
            .to_owned(),
        ProcessRefused::CantTake(tool) => {
            format!("The {} can't take what reaches it there.", tool.name())
        }
        ProcessRefused::NeedsDesign(tool) => {
            format!("The {} needs a design from the Designs tab.", tool.name())
        }
        ProcessRefused::Combing => "Tow can't be combed: card it.".to_owned(),
        ProcessRefused::NoHeat => "The Vat needs heat: a lit fire faced, a campfire by the \
            bench, or a town."
            .to_owned(),
        ProcessRefused::Bath => "The Vat takes Dye or a bottle of water, not both.".to_owned(),
        ProcessRefused::TooLittleDye => "Too little Dye for it: a bottle dyes 200 g.".to_owned(),
        ProcessRefused::NotFulling => {
            "Water fulls wool cloth once, or felts loose wool; nothing else.".to_owned()
        }
        ProcessRefused::Weave => "This thread can't be woven that way.".to_owned(),
        ProcessRefused::NeedsLoom => "Velvet, brocade and damask need a Loom.".to_owned(),
        ProcessRefused::Pattern => "Stripes, checks and tartan (wool twill) need two thread \
            colours; two colours need a pattern."
            .to_owned(),
        ProcessRefused::Cloth => "Lawn needs fine linen, plain; net is plain.".to_owned(),
    }
}

fn make_words(why: MakeRefused) -> &'static str {
    match why {
        MakeRefused::NotMade => "Tailoring can't make that.",
        MakeRefused::DraftUnfit => "The design asks for what can't be made.",
        MakeRefused::MissingTool(_) => "A design needs the Shears and the Needle on the row.",
        MakeRefused::NotInMaking(_) => {
            "The Cards, Spindle and Band Loom work fibre and thread, not a design."
        }
        MakeRefused::NoCloth => "Put cloth in a box.",
        MakeRefused::TooManyPieces => "Four pieces of cloth at most.",
        MakeRefused::NotCloth(_) => "Only cloth goes in as what it is made of.",
        MakeRefused::MixedCloth => "The pieces must all be of one cloth.",
        MakeRefused::NeedsWideCloth => "A narrow band won't do: it needs wide cloth.",
        MakeRefused::TooLittle(_) => "Too little cloth for it.",
        MakeRefused::WrongCloth => "It can't be made of this cloth.",
        MakeRefused::Thread => "It needs thread (enough of it).",
        MakeRefused::NoHeat => {
            "The Vat needs heat: a lit fire faced, a campfire by the \
            bench, or a town."
        }
        MakeRefused::Bath => {
            "The Vat takes Dye or a potion (not both), a potion only as \
            the last step; and Dye or a potion needs the Vat."
        }
        MakeRefused::TooLittleDye => "Too little Dye for it: a bottle dyes 200 g.",
        MakeRefused::Fur => "Its fur lining needs Fur leather (enough of it), and only it.",
        MakeRefused::Gold => "Its gold thread needs a Gold Ingot (enough of it), and only it.",
    }
}
