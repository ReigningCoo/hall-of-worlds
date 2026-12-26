//! What setting and disarming traps say (traps plan PR 7), and notices other
//! modules ask for (`Notify`).

use bevy::prelude::*;
use shared::protocol::Landed;
use shared::trap::{Disarmed, SetRefused, TrapLaid};

/// A notice another module asks for, such as a trap that can't be set
/// where the player chose.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Notify(pub String);

/// What `landed` says, if it is a trap's.
pub(super) fn trap_words(landed: &Landed) -> Option<String> {
    Some(match landed {
        Landed::TrapSet(Ok(laid)) => set_words(*laid),
        Landed::TrapSet(Err(refused)) => refused_words(*refused).to_owned(),
        Landed::Disarmed(Disarmed::Done) => "Disarmed it".to_owned(),
        Landed::Disarmed(Disarmed::Failed) => "You failed to disarm it".to_owned(),
        Landed::Disarmed(Disarmed::SetOff) => "You set it off!".to_owned(),
        _ => return None,
    })
}

/// What was set, and what it took.
fn set_words(TrapLaid { quality, arrows }: TrapLaid) -> String {
    let set = format!("Set a {quality:?} trap");
    match arrows {
        0 => set,
        1 => format!("{set}, loaded with 1 arrow"),
        _ => format!("{set}, loaded with {arrows} arrows"),
    }
}

/// Why a trap wasn't set.
fn refused_words(refused: SetRefused) -> &'static str {
    match refused {
        SetRefused::NotCarried => "You no longer carry it",
        SetRefused::WrongPlace => "It can't be set there",
        SetRefused::TooFar => "That's out of reach",
        SetRefused::Taken => "Another trap is there already",
        SetRefused::NotHere => "Traps can't be set here",
        SetRefused::TooMany => "You have too many traps set already",
        SetRefused::NotYours => "That trap isn't yours to link to",
        SetRefused::Link(_) => "It can't be linked to that trap",
        SetRefused::NoArrows => "You have no arrows to load it with",
    }
}

#[cfg(test)]
mod tests;
