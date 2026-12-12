//! What a message tells of harm or healing worth a number, and over whom.

use shared::combat::HarmKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::Points;

/// Over whom a number floats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Whose {
    /// The player.
    Player,
    /// Someone else in sight.
    Other(Id),
}

/// What a number is for: harm of a kind, or healing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Harm(HarmKind),
    Heal,
}

/// One number to float.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Told {
    pub whose: Whose,
    pub what: What,
    pub amount: Points,
    pub critical: bool,
    /// In the player's own fight (they did it or took it), not only seen.
    pub own: bool,
}

/// The number a message tells of, if any: harm that did nothing (stopped by
/// armour) and healing that gave nothing have none.
pub(super) fn told(message: &ServerMessage) -> Option<Told> {
    let over = |target: &Option<Id>| target.map_or(Whose::Player, Whose::Other);
    let found = match message {
        ServerMessage::AbilityLanded {
            target,
            landed:
                Landed::Hit {
                    harm,
                    critical,
                    kind,
                    ..
                },
            ..
        } => Told {
            whose: over(target),
            what: What::Harm(*kind),
            amount: *harm,
            critical: *critical,
            own: true,
        },
        ServerMessage::AbilityLanded {
            target,
            landed: Landed::Healed { amount, .. },
            ..
        } => Told {
            whose: over(target),
            what: What::Heal,
            amount: *amount,
            critical: false,
            own: true,
        },
        ServerMessage::Harmed {
            id,
            harm,
            critical,
            kind,
            ..
        } => Told {
            whose: Whose::Other(*id),
            what: What::Harm(*kind),
            amount: *harm,
            critical: *critical,
            own: false,
        },
        _ => return None,
    };
    (found.amount != Points::ZERO).then_some(found)
}

#[cfg(test)]
mod tests;
