//! Where a quest's open steps are on the world map: shared by the markers over
//! pois and gates (`poi_marks`) and the followed quest's dots (`dots`), so
//! both point to the same places.

use shared::poi::ChunkPos;
use shared::protocol::LogEntry;
use shared::quest::{Hook, Target};

use super::{QuestBook, done_steps};

/// Where a step is to be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StepPlace {
    /// A poi, by its chunk.
    Poi(ChunkPos),
    /// By the World Gate at this world map point, where someone escorted waits.
    Gate((i64, i64)),
}

/// Where each step of a quest taken that can be done now is, in their order.
/// Someone escorted is where they were found, then on the way home (the
/// giver's town), or by the gate the player left the planet by. A quest's own
/// dungeon is entered in its giver's town; the wilds round a town have no
/// place to mark.
pub(super) fn step_places(entry: &LogEntry, book: &QuestBook) -> Vec<StepPlace> {
    let done = done_steps(entry);
    (entry.steps.iter().enumerate())
        .filter(|(i, step)| !done[*i] && step.is_open(&done))
        .filter_map(|(_, step)| match step.target {
            Target::Poi {
                chunk,
                hook: Hook::Escortee,
            } => Some(match book.at_gates.get(&entry.id) {
                Some(&gate) => StepPlace::Gate(gate),
                None if book.escorting.contains(&entry.id) => StepPlace::Poi(entry.id.town),
                None => StepPlace::Poi(chunk),
            }),
            Target::Poi { chunk, .. } | Target::Town { chunk } | Target::Dungeon { chunk, .. } => {
                Some(StepPlace::Poi(chunk))
            }
            Target::Wilds { .. } => None,
        })
        .collect()
}
