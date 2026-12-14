//! A trap's burst told (traps plan PR 8): the fire, spores or dust over its
//! cells sent to every player whose level holds them (a cutout's in the
//! wilderness too), in their own visit's cells, for the client to draw.

use shared::protocol::{ServerMessage, SpellNews};
use shared::trap::{Burst, TrapBurst};

use super::TrapPlace;
use crate::connections::Client;

/// Tells everyone who can see `place` that `burst` shows over `cells` for
/// `seconds`.
pub(super) fn tell_burst(
    clients: &mut [Client],
    place: TrapPlace,
    cells: &[(i32, i32)],
    (burst, seconds): (Burst, u16),
) {
    for client in clients.iter_mut().filter(|client| !client.is_gone()) {
        let Some(visit) = &client.visit else {
            continue;
        };
        let cells: Vec<(i64, i64)> = (cells.iter())
            .filter_map(|&cell| visit.visit_cell(place, cell))
            .collect();
        if cells.is_empty() {
            continue;
        }
        let news = TrapBurst {
            cells,
            burst,
            seconds,
        };
        client
            .link
            .send(&ServerMessage::Spell(SpellNews::TrapBurst(news)));
    }
}
