//! Where the maps point in The Way Inn (`InnNews::Dots`): to each of its folk
//! who wants the player now, as Garrick is always wandering off. Those with a
//! marker that isn't the grey "?" of a quest under way (`follow.rs`), where
//! they stand, in sight or not; or the stairs to the ground floor
//! when they are on it and the player isn't.

use shared::id::Id;
use shared::inn::{LOWER, UPSTAIRS, spots};
use shared::protocol::Marker;
use shared::tutorial::{TutorialBook, TutorialStage};

use super::follow::staff_wanted;
use crate::ServerWorld;
use crate::connections::Client;

/// The cells to point to on the player's level, given the markers they see
/// there.
pub(super) fn dots(
    client: &Client,
    world: &ServerWorld,
    markers: &[(Id, Marker)],
) -> Vec<(i64, i64)> {
    let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) else {
        return Vec::new();
    };
    let wanted =
        |id: Id| (markers.iter()).any(|&(marked, marker)| marked == id && marker != Marker::Taken);
    let mobs = world.populations.0.get(&visit.population());
    let mut cells: Vec<(i64, i64)> = (mobs.iter())
        .flat_map(|population| &population.mobs)
        .filter(|mob| wanted(mob.id))
        .map(|mob| mob.position)
        .collect();
    // (The ground floor may not be in use, so its folk aren't looked for.)
    let stairs = match visit.index() {
        UPSTAIRS => Some(spots::STAIRS),
        LOWER => Some(spots::STAIR_DOWN),
        _ => None,
    };
    if cells.is_empty() && someone_wants_them(&client.inn.tutorial.saved.book) {
        cells.extend(stairs);
    }
    cells.sort_unstable();
    cells
}

/// Whether Garrick or one of the staff wants the player now.
fn someone_wants_them(book: &TutorialBook) -> bool {
    match book.stage() {
        TutorialStage::Offered(_) | TutorialStage::Ready(_) => true,
        TutorialStage::UnderWay(_) => staff_wanted(book).is_some(),
        TutorialStage::Finished => false,
    }
}
