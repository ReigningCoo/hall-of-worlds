//! Aiming a blow (weapon damage and armour plan PR 4, owner 2026-11-29): the
//! attacker's weapon skill against the defender's Defence skill moves both where
//! it lands and how it harms, from blind chance towards the best there is.
//!
//! - Where: at no aim, by the places' sizes; at full aim, the most vulnerable
//!   place gets at most `BEST_MOST` (about a third, so defenders can't just guard
//!   one place), the rest shared by size and vulnerability.
//! - How: at no aim, by the weapon's split; at full aim, always the type that
//!   harms most at that place (through its armour).

use super::{DamageType, Split};
use crate::protection::{Guard, expected_through};
use crate::rng::Rng;

/// The most of a master's blows the most vulnerable place gets, per mille, unless
/// it is that big already.
pub const BEST_MOST: u64 = 333;

/// How well a blow is aimed, per mille: the attacker's weapon skill (a
/// percentage) against the defender's Defence skill. A master against a novice
/// 1000, equal masters 500, a novice 0.
pub fn aim(attack_percent: u64, defence_percent: u64) -> u64 {
    let attack = attack_percent.min(100);
    attack * 10 * 100 / (100 + defence_percent.min(100))
}

/// The type of the weapon's split that harms most through `guards` (ties to the
/// one it does more of), with what gets through of 1000.
pub fn best_type(split: &Split, guards: &[Guard]) -> (DamageType, u64) {
    DamageType::ALL
        .into_iter()
        .filter(|kind| split.of_type(*kind) > 0)
        .map(|kind| (kind, expected_through(guards, kind, 1000)))
        .max_by_key(|(kind, through)| (*through, split.of_type(*kind)))
        .unwrap_or((
            DamageType::Blunt,
            expected_through(guards, DamageType::Blunt, 1000),
        ))
}

/// Picks one of the places, given each one's share by size and how vulnerable
/// it is (per mille: its damage times what gets through its armour), at `aim`.
pub fn choose_place(shares: &[u32], vulnerable: &[u64], aim: u64, rng: &mut Rng) -> usize {
    let Some(best) = (0..shares.len()).max_by_key(|&i| (vulnerable[i], shares[i])) else {
        return 0;
    };
    let share = |i: usize| u64::from(shares[i]);
    let best_share = share(best).max(BEST_MOST);
    let rest: u64 = (0..shares.len())
        .filter(|&i| i != best)
        .map(|i| share(i) * vulnerable[i])
        .sum();
    let aimed = |i: usize| match (i == best, rest) {
        (true, _) => best_share,
        // Nothing else to aim for: the rest by size.
        (false, 0) => share(i),
        (false, rest) => (1000 - best_share) * share(i) * vulnerable[i] / rest,
    };
    let aim = aim.min(1000);
    let weights: Vec<u64> = (0..shares.len())
        .map(|i| share(i) * (1000 - aim) + aimed(i) * aim)
        .collect();
    pick(&weights, rng)
}

/// Picks how a blow harms: by `split` at no aim, `best` at full aim.
pub fn choose_type(split: &Split, best: DamageType, aim: u64, rng: &mut Rng) -> DamageType {
    let aim = aim.min(1000);
    let weights: Vec<u64> = DamageType::ALL
        .iter()
        .map(|kind| {
            let by_split = u64::from(split.of_type(*kind)) * (1000 - aim);
            by_split + if *kind == best { 1000 * aim } else { 0 }
        })
        .collect();
    DamageType::ALL[pick(&weights, rng)]
}

/// An index by weight; the first when they are all nothing.
fn pick(weights: &[u64], rng: &mut Rng) -> usize {
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return 0;
    }
    let mut roll = rng.range_u64(0, total);
    for (i, weight) in weights.iter().enumerate() {
        if roll < *weight {
            return i;
        }
        roll -= weight;
    }
    weights.len() - 1
}
