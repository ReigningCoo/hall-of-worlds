//! What setting and disarming traps say (traps plan PR 7), and notices other
//! modules ask for (`Notify`).

use bevy::prelude::*;
use shared::protocol::Landed;
use shared::trap::{Disarmed, SetRefused};

/// A notice another module asks for, such as a trap that can't be set
/// where the player chose.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Notify(pub String);

/// What `landed` says, if it is a trap's.
pub(super) fn trap_words(landed: &Landed) -> Option<String> {
    Some(match landed {
        Landed::TrapSet(Ok(quality)) => format!("Set a {quality:?} trap"),
        Landed::TrapSet(Err(refused)) => refused_words(*refused).to_owned(),
        Landed::Disarmed(Disarmed::Done) => "Disarmed it".to_owned(),
        Landed::Disarmed(Disarmed::Failed) => "You failed to disarm it".to_owned(),
        Landed::Disarmed(Disarmed::SetOff) => "You set it off!".to_owned(),
        _ => return None,
    })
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
    }
}
