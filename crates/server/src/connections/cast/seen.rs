//! Who is told how a spell looks: its caster, and every player who can see
//! some of it, so that nobody learns of what happens behind a wall. What
//! they can't see of it (who it hit out of their sight) is left out. Fog and
//! a Light's glow are told to everyone on the level instead (`flight.rs`'s
//! `tell_level`): they last, and may be come upon later.

use shared::protocol::{ServerMessage, SpellNews};
use shared::spell::{Look, Shown, Where};
use shared::spot::{CELL_SPAN, Spot};

use super::super::Client;
use super::creatures::Present;

/// Whether the player sees `spot` (off levels, only the caster is told, who
/// is asked nothing).
pub(in crate::connections) fn sees(client: &mut Client, spot: Spot) -> bool {
    let (x, y) = spot.cell();
    (client.visit.as_mut()).is_some_and(|visit| visit.can_see(x, y))
}

/// Points along the way from `from` to `to`, half a cell apart or less.
pub(in crate::connections) fn along(from: Spot, to: Spot) -> impl Iterator<Item = Spot> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let steps = dx.abs().max(dy.abs()) / (CELL_SPAN / 2) + 1;
    (0..=steps).map(move |n| from.offset(dx * n / steps, dy * n / steps))
}

/// The player casting, by their place among the clients (none for a mob).
fn caster(present: &Present) -> Option<usize> {
    present.players.first().copied().flatten()
}

/// The players who see a missile's way from `from` to `to`, and its caster,
/// by their places among the clients.
pub(super) fn watchers(
    clients: &mut [Client],
    present: &Present,
    (from, to): (Spot, Spot),
) -> Vec<usize> {
    let caster = caster(present);
    (present.players.iter().flatten().copied())
        .filter(|&player| {
            let client = &mut clients[player];
            caster == Some(player) || along(from, to).any(|spot| sees(client, spot))
        })
        .collect()
}

/// Tells of a where to each who sees it: a beam seen anywhere on its way, a
/// touch or ring seen where it starts; of one starting out of sight, only a
/// flash on whoever they see hit.
pub(super) fn tell_where(clients: &mut [Client], present: &Present, shown: Shown) {
    let caster = caster(present);
    for player in present.players.iter().flatten().copied() {
        let client = &mut clients[player];
        let shown = if caster == Some(player) {
            Some(shown.clone())
        } else {
            as_seen(client, &shown)
        };
        if let Some(shown) = shown {
            let news = ServerMessage::Spell(SpellNews::Where(shown));
            client.link.send(&news);
        }
    }
}

/// `shown` as `client` sees it, if they see any of it.
fn as_seen(client: &mut Client, shown: &Shown) -> Option<Shown> {
    let mut seen = shown.clone();
    seen.hits.retain(|&hit| sees(client, hit));
    seen.ends
        .retain(|&end| along(shown.from, end).any(|spot| sees(client, spot)));
    let whole = match shown.place {
        Where::Beam => !seen.ends.is_empty(),
        Where::Touch | Where::Surround => sees(client, shown.from),
        Where::Point | Where::Missile => false,
    };
    if !whole {
        // Not told where it came from.
        seen.from = *seen.hits.first()?;
        seen.place = Where::Point;
        seen.reach = 0;
        seen.ends.clear();
    }
    Some(seen)
}

/// Tells of an effect step landing on whoever stands at `on` to its caster
/// and each who sees one of them.
pub(super) fn tell_landed(clients: &mut [Client], present: &Present, on: Vec<Spot>, look: Look) {
    let caster = caster(present);
    for player in present.players.iter().flatten().copied() {
        let client = &mut clients[player];
        let mut on = on.clone();
        if caster != Some(player) {
            on.retain(|&spot| sees(client, spot));
            if on.is_empty() {
                continue;
            }
        }
        let news = ServerMessage::Spell(SpellNews::Landed { on, look });
        client.link.send(&news);
    }
}

#[cfg(test)]
pub(in crate::connections) mod tests;
