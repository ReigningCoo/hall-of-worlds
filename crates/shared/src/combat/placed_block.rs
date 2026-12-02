//! Shields set on the ground stopping shots (shields plan PR 8,
//! `shield::PlacedShield`): someone crouched just behind one is covered from
//! shots coming from in front of it, by its height against theirs. The best
//! cover among those sheltering them is rolled once. Blows aren't stopped.

use crate::creature::{CreatureKind, Size};
use crate::rng::Rng;
use crate::shield::{Family, PlacedShield};
use crate::spot::Spot;

/// The chance, per mille, the shields standing in `placed` stop a shot from
/// `from` at someone of `kind` and `size` at `at`, and the family of the
/// one that would: 0 and `None` when none shelters them.
pub fn placed_block_chance(
    placed: &[(Spot, PlacedShield)],
    (kind, size, at): (CreatureKind, Size, Spot),
    from: Spot,
) -> (u32, Option<Family>) {
    (placed.iter())
        .filter(|(spot, shield)| shield.shelters(*spot, (at, size), from))
        .map(|(_, shield)| (shield.cover_for(kind, size), Some(shield.form.family())))
        .max_by_key(|(chance, _)| *chance)
        .unwrap_or((0, None))
}

/// The placed shield that stops this shot (`placed_block_chance`), rolled
/// from `rng`.
pub fn placed_block(
    placed: &[(Spot, PlacedShield)],
    defender: (CreatureKind, Size, Spot),
    from: Spot,
    rng: &mut Rng,
) -> Option<Family> {
    let (chance, family) = placed_block_chance(placed, defender, from);
    let stops = chance > 0 && rng.range_u64(0, 1000) < u64::from(chance);
    family.filter(|_| stops)
}
