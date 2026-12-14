//! How much money a mob starts with: one amount in copper, rolled on its own, which
//! the server turns into the fewest coins (`item::coin_items`).

use crate::behaviour::Member;
use crate::creature::CreatureKind;
use crate::rng::Seed;

/// Which roll of a mob's own is its money's, clear of its gear's places.
const COIN_ROLL: i64 = 1100;

/// For each kind with money: the chance in 100 of having any, and the least and
/// most it then has, in copper. First guesses.
fn purse_of(kind: CreatureKind) -> Option<(u64, u64, u64)> {
    match kind {
        CreatureKind::Beggar => Some((40, 1, 30)),
        CreatureKind::Kobold => Some((30, 5, 150)),
        CreatureKind::Goblin => Some((30, 5, 200)),
        CreatureKind::Orc => Some((30, 20, 800)),
        CreatureKind::Giant => Some((30, 100, 5000)),
        // Bestiary plan PR 2.
        CreatureKind::Birdfolk => Some((30, 5, 200)),
        CreatureKind::Centaur => Some((30, 10, 400)),
        CreatureKind::ScorpionMan => Some((30, 10, 500)),
        CreatureKind::Drider => Some((25, 20, 600)),
        CreatureKind::Minotaur => Some((20, 50, 1500)),
        _ => None,
    }
}

/// How much money, in copper, a mob of this kind starts with, by its rolls.
#[cfg(test)]
pub(super) fn roll_coins(roll: &impl Fn(i64) -> u64, kind: CreatureKind) -> u64 {
    coins_from(roll, purse_of(kind))
}

/// How much money a band member starts with: its placed band's purse
/// (`outlaw_gear`) where it has one, else its kind's.
pub(super) fn roll_member_coins(roll: &impl Fn(i64) -> u64, member: Member) -> u64 {
    let own = member
        .placed_key()
        .and_then(super::outlaw_gear::band_purse_of);
    coins_from(roll, own.or_else(|| purse_of(member.kind)))
}

fn coins_from(roll: &impl Fn(i64) -> u64, purse: Option<(u64, u64, u64)>) -> u64 {
    let Some((chance, least, most)) = purse else {
        return 0;
    };
    let mut rng = Seed::new(roll(COIN_ROLL)).rng();
    if rng.range_u64(0, 100) >= chance {
        return 0;
    }
    rng.range_u64(least, most + 1)
}
