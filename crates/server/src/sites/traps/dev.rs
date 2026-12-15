//! Dev tools for traps (traps plan PR 11): Show All Traps (every trap on the
//! player's level known to them, kinds and safeties), Show Puzzle Parts
//! (trap puzzles plan PR 4: every part on it told, seen or not) and Set Trap Here (a
//! trap put on a cell by them as the generators would, theirs to meet, kept
//! with the site's own), also the debug API's `server.trap`.

use shared::dungeon::Cell;
use shared::furniture::Furniture;
use shared::item::Quality;
use shared::protocol::{DevSafety, DevTraps};
use shared::trap::{Safety, SafetyKind, SetTrap, Setter, TrapAt, TrapPiece};

use super::{TrapPlace, traps_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;

/// A trap a dev tool puts down.
pub(crate) struct DevTrap {
    pub(crate) piece: TrapPiece,
    /// The cell, on the player's level.
    pub(crate) at: (i64, i64),
    /// Whether the player knows its kind (else only that it is there).
    pub(crate) identified: bool,
    /// Not hidden: seen by all, as a sprung pit or caltrops.
    pub(crate) seen: bool,
    pub(crate) safety: Option<DevSafety>,
}

/// Answers `ClientMessage::DevTraps`. Whether the client is still welcome.
pub(crate) fn dev_traps(client: &mut Client, world: &mut ServerWorld, ask: DevTraps) -> bool {
    match ask {
        DevTraps::ShowAll => show_all_traps(client, world),
        DevTraps::ShowParts => show_puzzle_parts(client, world),
        DevTraps::SetHere { piece, safety } => {
            let Some(at) = client.visit.as_ref().map(|visit| visit.position()) else {
                return true;
            };
            let trap = DevTrap {
                piece,
                at,
                identified: true,
                seen: false,
                safety,
            };
            if let Err(why) = put_dev_trap(client, world, trap) {
                bevy::log::warn!("Set Trap Here refused: {why}");
            }
        }
    }
    true
}

/// They learn every trap on the levels their visit meets, all of each.
fn show_all_traps(client: &mut Client, world: &mut ServerWorld) {
    let Some(places) = client.visit.as_ref().map(|visit| visit.trap_places()) else {
        return;
    };
    for place in places {
        for trap in traps_on(world, place).to_vec() {
            client.detect_trap(place, &trap);
        }
    }
}

/// Show Puzzle Parts: they are told every part on the levels their visit
/// meets, seen or not, until they leave (`GroundTold::show_parts`), and
/// learn all of each part's trap, wherever it is.
fn show_puzzle_parts(client: &mut Client, world: &mut ServerWorld) {
    let Some(places) = client.visit.as_ref().map(|visit| visit.trap_places()) else {
        return;
    };
    client.ground_told.show_parts = true;
    for place in places {
        for part in super::parts::parts_on(world, place) {
            client.detect_trap(part.place, &part.trap);
        }
        for trap in traps_on(world, place).to_vec() {
            if trap.puzzle.is_some() {
                client.detect_trap(place, &trap);
            }
        }
    }
}

/// Puts `order` down (a door's or chest's trap on one there), the player
/// knowing it; the trap and where it is kept, or why not.
pub(crate) fn put_dev_trap(
    client: &mut Client,
    world: &mut ServerWorld,
    order: DevTrap,
) -> Result<(SetTrap, TrapPlace), String> {
    let visit = (client.visit.as_ref()).ok_or("not on a level")?;
    let (x, y) = order.at;
    let (place, (cx, cy)) = (visit.trap_cell((x, y))).ok_or("no traps kept there")?;
    let level = visit.cells();
    let chest = (level.furniture())
        .find(|f| matches!(f.furniture, Furniture::Chest { .. }) && f.cells().any(|c| c == (x, y)));
    let at = match (level.cell(x, y), chest) {
        (Cell::Door, _) => TrapAt::Door { x: cx, y: cy },
        (_, Some(_)) => TrapAt::Chest { x: cx, y: cy },
        _ => TrapAt::Cell { x: cx, y: cy },
    };
    let wall = (-2..=2_i64)
        .flat_map(|dy| (-2..=2_i64).map(move |dx| (dx, dy)))
        .map(|(dx, dy)| (x + dx, y + dy))
        .find(|&(wx, wy)| level.cell(wx, wy).is_wall());
    let wall = wall.map(|(wx, wy)| (cx + (wx - x) as i32, cy + (wy - y) as i32));
    let mut trap = SetTrap::new(new_id(), order.piece, at, Quality::Common, Setter::Site);
    trap.hidden = !order.seen;
    trap.safety = match order.safety {
        None => None,
        Some(DevSafety::Lock) => Some(Safety::new(SafetyKind::Lock(new_id()), (cx, cy))),
        Some(kind) => {
            let kind = match kind {
                DevSafety::Lever => SafetyKind::Lever,
                DevSafety::Hole => SafetyKind::Hole,
                _ => SafetyKind::HeatCatch,
            };
            Some(Safety::new(kind, wall.ok_or("no wall within 2 cells")?))
        }
    };
    let levels = &mut world.site_mut(place.site).levels;
    let kept = levels.entry(place.index).or_default();
    kept.traps.get_or_insert_default().push(trap.clone());
    match (order.identified, trap.safety.is_some()) {
        (true, true) => client.detect_trap(place, &trap),
        (identified, _) => client.learn_trap(place, &trap, identified),
    };
    Ok((trap, place))
}
