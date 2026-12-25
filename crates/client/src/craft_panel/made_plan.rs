//! What a panel keeps of a run to show at its end (`Running::planned`), put
//! right by what the server says it really made (`ServerMessage::Made`): each
//! of several runs is rolled anew, so a later one may make another make of
//! the thing than Start showed.

use shared::item::Item;

/// What one run makes, as a panel keeps it.
pub trait Plan: Sized {
    /// What to keep now that a run made `item`; `None` leaves it as it was.
    fn made(_item: &Item) -> Option<Self> {
        None
    }
}

/// The crafts that show an item show the one made.
impl Plan for Item {
    fn made(item: &Item) -> Option<Self> {
        Some(item.clone())
    }
}

/// Cooking and Alchemy make the same every run, but for its quality.
impl Plan for shared::cooking::Planned {}
impl Plan for shared::alchemy::Planned {}
