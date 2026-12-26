//! The trade window's words: refusals, and how a trade ended (with what was
//! paid or received in words; the sums are coin pictures, `show`'s).

use shared::protocol::TradeEnd;
use shared::trade::{Payment, Refusal};

pub(super) use crate::common::coins_words;

/// Why a change, or completing, was refused.
pub(super) fn refusal_words(why: Refusal) -> &'static str {
    match why {
        Refusal::NotStocked => "They no longer have that.",
        Refusal::NotCarried => "You no longer have that.",
        Refusal::NotForSale => "They won't take that.",
        Refusal::AlreadyIn => "That is in the trade already.",
        Refusal::TooShort => "That is less than they will take.",
        Refusal::CantAfford => "You can't pay for that.",
        Refusal::NoRoom => "You have no room for it.",
        Refusal::NotHere => "You are too far away to trade.",
        Refusal::Nothing => "There is nothing to trade.",
        Refusal::Never => "They don't trade.",
        Refusal::Busy => "They are busy.",
        Refusal::Unclaimed => "Take what you received first.",
        Refusal::Denied => "They said no.",
        Refusal::NoRoomForPet => {
            "You have no room for another pet: bring fewer, or keep one in a Pet Basket at The Way Inn."
        }
        Refusal::NotBetter => "They can't carry that: they have no room for it.",
        Refusal::Locked => "It is locked: unlock it to trade it.",
        Refusal::Changed => "The trade has changed: look again, then lock in.",
        Refusal::TooUnhappy => "They won't give that up: it would leave them too unhappy.",
    }
}

/// Whether it ended with things changing hands, so what is said of it is no
/// warning.
pub(super) fn went_through(why: TradeEnd) -> bool {
    matches!(why, TradeEnd::Completed { .. } | TradeEnd::Exchanged)
}

/// How a trade ended, if worth saying: what was paid or received, or that
/// the player walked away.
pub(super) fn ended_words(why: TradeEnd) -> Option<String> {
    match why {
        TradeEnd::Completed { paid, payment } => {
            let sum = match paid {
                0 => "Traded.".to_owned(),
                paid if paid > 0 => format!("Paid {}.", coins_words(paid as u64)),
                paid => format!("Received {}.", coins_words(paid.unsigned_abs())),
            };
            Some(match payment {
                Payment::Haggled { .. } => format!("{sum} They let you haggle."),
                Payment::Tip { .. } => format!("{sum} They thank you for the tip."),
                Payment::Exact => sum,
            })
        }
        TradeEnd::Closed => None,
        TradeEnd::OutOfReach => Some("You walked away: nothing was traded.".to_owned()),
        TradeEnd::Exchanged => Some("Traded.".to_owned()),
        TradeEnd::Denied => Some("They said no.".to_owned()),
    }
}
