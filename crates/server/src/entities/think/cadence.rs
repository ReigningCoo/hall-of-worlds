//! How long a mob goes between thoughts, by its category and what it is about.

use shared::energy::ACTION_TICKS_PER_SECOND;

use super::super::{ATTACK_GAP, Doing};
use super::{Category, glance::Glance};

const SECOND: u64 = ACTION_TICKS_PER_SECOND as u64;
/// How often a mob in a fight thinks at the most, in ticks: twice a second.
/// Casters think of casting and every mob of drinking this often too
/// (`cast_turn`, `drink_turn`).
pub(crate) const IN_FIGHT: u64 = SECOND / 2;
/// Further than this many cells from every player on its level, a mob is far.
pub(super) const FAR: i64 = 32;
/// A mob far from every player thinks this many times less often.
const FAR_SLOWER: u64 = 4;

/// What a mob is about, for how often it thinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tier {
    /// Nobody in view and nothing to go after: grazing, resting, going home.
    Calm,
    /// Someone in view, or going after or looking into something.
    Stalking,
    /// Going after an enemy, guarding, fleeing or breaking out.
    Fighting,
}

impl Tier {
    /// What one `doing` this, seeing what `glance` saw, is about.
    pub(super) fn of(doing: &Doing, glance: Glance) -> Self {
        match *doing {
            Doing::Going { gap, .. } | Doing::Following { gap, .. } if gap == ATTACK_GAP => {
                Self::Fighting
            }
            Doing::Fleeing { .. } | Doing::Breakout { .. } | Doing::Guarding { .. } => {
                Self::Fighting
            }
            Doing::Going { .. }
            | Doing::Following { .. }
            | Doing::Tracking { .. }
            | Doing::Investigating { .. }
            | Doing::Taking { .. }
            | Doing::Shying { .. } => Self::Stalking,
            Doing::Idle
            | Doing::Settling { .. }
            | Doing::GoingHome { .. }
            | Doing::Eating { .. } => match glance.seen {
                0 => Self::Calm,
                _ => Self::Stalking,
            },
        }
    }
}

/// The shortest and longest wait between thoughts, in ticks: fighting ½ to
/// 1 s (a caster ½ s), stalking 1 to 2 s, calm 3 to 6 s (prey grazing 5 to
/// 10 s).
pub(super) fn span(category: Category, tier: Tier) -> (u64, u64) {
    match (tier, category) {
        (Tier::Fighting, Category::Caster) => (IN_FIGHT, IN_FIGHT),
        (Tier::Fighting, _) => (IN_FIGHT, SECOND),
        (Tier::Stalking, _) => (SECOND, 2 * SECOND),
        (Tier::Calm, Category::Prey) => (5 * SECOND, 10 * SECOND),
        (Tier::Calm, _) => (3 * SECOND, 6 * SECOND),
    }
}

/// How many ticks until it thinks again within `span`, by `roll` (a hash of
/// its id and how often it has thought, so mobs spread out), `FAR_SLOWER`
/// times longer when `far` from every player.
pub(super) fn wait((least, most): (u64, u64), far: bool, roll: u64) -> u64 {
    let wait = least + roll % (most - least + 1);
    match far {
        true => wait * FAR_SLOWER,
        false => wait,
    }
}
