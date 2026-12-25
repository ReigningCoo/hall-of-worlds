//! Activities acted out (animation plan PR 6): felling, crafting at a bench,
//! gathering, eating and drinking, collecting water, butchering, setting
//! things down, as loops of keys in one table (`table.rs`), so a later
//! activity is one row. Abilities that are activities come as `Acting`
//! (`acted`); what the server says someone is busy at outside abilities
//! (`ServerMessage::Busy`) as `Doing` (`doing.rs`). Sitting on seats is
//! `sit.rs`'s.

mod doing;
mod key;
mod low;
mod pick_up;
mod pose;
mod sit;
mod table;
mod timing;

pub(in crate::animation) use doing::{Doing, take_busy};
pub(in crate::animation) use pick_up::pick_up_at_once;
pub(in crate::animation) use sit::{Sitting, on_seat, seated};
pub(in crate::animation) use timing::{acted, doing};

use shared::ability::Ability;
use shared::protocol::Busy;

/// What someone is seen doing, each a row of `table.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::animation) enum Activity {
    /// Felling a tree: an axe swung from the side.
    Chop,
    /// Splitting kindling: an axe brought down overhead.
    Split,
    /// Smithing, jewellery and repairs: a hammer in short strokes.
    Hammer,
    /// Cooking, alchemy and brewing: stirring round.
    Stir,
    /// Pottery and pressing: both hands kneading down.
    Knead,
    /// Woodwork: sawing to and fro.
    Saw,
    /// Tailoring and leatherwork: drawing a needle through.
    Sew,
    /// Glassblowing: the blowing iron held up to the mouth and turned.
    Blow,
    /// Collecting water: crouched, both hands dipped and lifted.
    Scoop,
    /// Making a campfire: crouched, laying kindling.
    Kindle,
    /// Picking: bending to the plant and plucking.
    Pick,
    /// Butchering: crouched over the corpse, cutting.
    Butcher,
    /// Eating: a hand to the mouth.
    Eat,
    /// Drinking: a hand raised to the mouth, the head tipped back.
    Drink,
    /// Putting something down or taking it up.
    SetDown,
    /// Taking something off the ground: a quick crouch, one hand down.
    PickUp,
    /// Hands held up to a dark gate.
    Relight,
}

impl Activity {
    /// The activity an ability is, if it is one.
    pub fn of_ability(ability: Ability) -> Option<Self> {
        Some(match ability {
            Ability::FellTree => Self::Chop,
            Ability::CutKindling => Self::Split,
            Ability::Smith | Ability::Jewellery | Ability::Repair => Self::Hammer,
            Ability::Cook | Ability::Alchemy | Ability::Ferment => Self::Stir,
            Ability::Pottery | Ability::PressOil | Ability::PressJuice => Self::Knead,
            Ability::Woodwork => Self::Saw,
            Ability::Tailor | Ability::Leatherwork => Self::Sew,
            Ability::Glassblowing => Self::Blow,
            Ability::CollectWater => Self::Scoop,
            Ability::MakeCampfire => Self::Kindle,
            Ability::Place => Self::SetDown,
            _ => return None,
        })
    }

    /// The activity the server says someone is busy at.
    pub fn of_busy(busy: Busy) -> Self {
        match busy {
            Busy::Pick => Self::Pick,
            Busy::Butcher => Self::Butcher,
            Busy::Eat => Self::Eat,
            Busy::Drink => Self::Drink,
            Busy::SetDown => Self::SetDown,
            Busy::PickUp => Self::PickUp,
            Busy::Relight => Self::Relight,
            Busy::Work(ability) => Self::of_ability(ability).unwrap_or(Self::Stir),
        }
    }
}

#[cfg(test)]
mod tests;
