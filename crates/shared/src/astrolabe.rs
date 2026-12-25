//! Choosing on the Astrolabe in The Way Inn's foyer (the endgame): what a
//! player asks of their own, and the rules both sides go by. Its address is a
//! gate's 7 runes, or runes that are no gate's (`dialled`); only a gate's is
//! ever kept, so whatever ends an address that leads nowhere puts back the last
//! that led somewhere.
//!
//! See `docs/context/shared/astrolabe.md`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::hall::{GateAddress, GateCode, GatePlace};
use crate::inn;
use crate::potion::COLLECT_REACH;
use crate::rune::{BEYOND_LENGTH, KnownRunes, TriedKey};
use crate::spot::Spot;
use crate::world_gate::WORLD_GATES;

/// What a player asks of their Astrolabe (`ClientMessage::Astrolabe`). The
/// server says what it shows then (`GateNews`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AstrolabeAsk {
    /// A golden hand: the planet's next gate, or the one before.
    Turn { forward: bool },
    /// The window: a visited planet, by its seed.
    Planet { seed: u32 },
    /// Changing the rune at `at` along the address, seen as `from`, to `to`.
    Rune { at: u8, from: u8, to: u8 },
    /// Eight runes, a longer address than any gate's: the server alone knows
    /// whether anything answers it (`GateNews::Beyond`).
    Beyond(TriedKey),
    /// Leaving it: an address that leads nowhere goes.
    Close,
}

/// What a gate's address leads to. The key to what lies beyond the Hall, a rune
/// longer, is asked by itself (`AstrolabeAsk::Beyond`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialled {
    Gate(GatePlace),
    Nowhere,
}

pub fn dialled(code: GateCode) -> Dialled {
    code.place().map_or(Dialled::Nowhere, Dialled::Gate)
}

/// Whether someone at `at` on floor `index` of the inn is at the Astrolabe:
/// near enough to any part of it.
pub fn in_reach(index: u32, at: Spot) -> bool {
    let reach = u128::from(COLLECT_REACH).pow(2);
    let near = |cell| at.distance_squared(Spot::middle_of(cell)) <= reach;
    index == inn::GROUND && inn::astrolabe().cells().any(near)
}

/// The gate of the same planet after `gate`, or before it, round all of them.
pub fn turned(gate: GatePlace, forward: bool) -> GatePlace {
    let gates = WORLD_GATES as u8;
    let by = if forward { 1 } else { gates - 1 };
    let address = gate.address();
    let entrance = (address.entrance() + by) % gates;
    GateAddress::new(address.seed(), entrance).map_or(gate, GateAddress::place)
}

/// The planets whose gates (`GatePlace::number`s) someone has been through, by
/// seed: those the window offers.
pub fn visited_planets(gates: impl IntoIterator<Item = u32>) -> BTreeSet<u32> {
    let planet = |gate| GatePlace::from_number(gate).address().seed();
    gates.into_iter().map(planet).collect()
}

/// The gate the window goes to on a planet: its first, whose runes are the
/// planet's own name (`GateCode::of_planet`). `None` if the Hall has no such
/// planet.
pub fn planet_gate(seed: u32) -> Option<GatePlace> {
    GateAddress::new(seed, 0).map(GateAddress::place)
}

/// `code` with the rune at `at`, which must be `from`, made `to`. `None` unless
/// both are known (owner).
pub fn changed(
    code: GateCode,
    known: KnownRunes,
    (at, from, to): (u8, u8, u8),
) -> Option<GateCode> {
    let mut code = code;
    let rune = code.0.get_mut(usize::from(at))?;
    if *rune != from || !known.can_change(from, to) {
        return None;
    }
    *rune = to;
    Some(code)
}

/// Whether the longer address can be tried at all: once enough runes are known
/// to fill it, whichever they are, so that it says nothing of the key.
pub fn can_go_longer(known: KnownRunes) -> bool {
    known.iter().count() >= BEYOND_LENGTH
}

#[cfg(test)]
mod tests;
