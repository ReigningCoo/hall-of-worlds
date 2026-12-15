//! Puzzle parts as a player knows them (trap puzzles plan PR 3), told with
//! their level's traps (`ServerMessage::Traps`): every part on their level
//! they see now or have seen (its cell remembered), as it is now, being
//! visible things like doors; and the trap it works once they know all of
//! that trap (Detect Traps near the part, or near the trap, `looked.rs`).
//! Dev tools' Show Puzzle Parts tells every part on the level, seen or not.

use shared::protocol::level_chunk;
use shared::trap::KnownPart;

use super::parts::parts_on;
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::Visit;

/// The parts `client` knows on the levels `visit` meets, cells in the
/// visit's.
pub(super) fn known_parts(
    client: &Client,
    visit: &mut Visit,
    world: &mut ServerWorld,
) -> Vec<KnownPart> {
    let mut known = Vec::new();
    for place in visit.trap_places() {
        for here in parts_on(world, place) {
            let at = here.part.at;
            let Some((x, y)) = visit.visit_cell(place, at.cell) else {
                continue;
            };
            let remembered = (client.character.memory.get(&place.site))
                .and_then(|site| site.get(&place.index))
                .is_some_and(|masks| {
                    let (chunk, bit) = level_chunk(i64::from(at.cell.0), i64::from(at.cell.1));
                    masks.get(&chunk).is_some_and(|mask| mask & (1 << bit) != 0)
                });
            let shown = client.ground_told.show_parts;
            if !remembered && !shown && !visit.can_see(x, y) {
                continue;
            }
            let moved = |(cx, cy): (i32, i32)| -> Option<(i32, i32)> {
                let (dx, dy) = (x - i64::from(at.cell.0), y - i64::from(at.cell.1));
                let wx = i32::try_from(i64::from(cx) + dx).ok()?;
                Some((wx, i32::try_from(i64::from(cy) + dy).ok()?))
            };
            let Some(cell) = moved(at.cell) else { continue };
            let wall = at.wall.and_then(moved);
            let trap = client
                .knows_all_of(here.place, &here.trap)
                .then_some(here.trap.id);
            known.push(KnownPart {
                kind: here.part.kind,
                cell,
                wall,
                now: here.part.now,
                trap,
            });
        }
    }
    known.sort_by_key(|part| (part.cell, part.wall));
    known
}
