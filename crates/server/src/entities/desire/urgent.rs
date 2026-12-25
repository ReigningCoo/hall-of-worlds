//! In a fight a mob takes nothing from the ground but a healing potion it
//! needs at once (mob combat abilities plan PR 7): one it sees lying within
//! `URGENT_WITHIN` cells, when it would drink it now (`choice`'s
//! `needs_potion`, `heals_now`). Going for it wins over fighting on; once
//! taken, it drinks it in its next fighting turn.

use shared::behaviour::{BehaviourDef, Desire};
use shared::dungeon::Level;
use shared::grimoire::Grimoire;

use super::super::choice::{Choice, Scored, enemy_of, heals_now, needs_potion};
use super::super::curious::sees_cell;
use super::super::{Doing, Mob, cells_apart};
use super::Lying;

/// How near a potion must lie for a mob in a fight to go for it, in cells.
pub(in crate::entities) const URGENT_WITHIN: i64 = 3;

/// Going for a potion to drink now, for `mob` in a fight (`enemy` seen,
/// `pressed` by one next to it), among the bags it sees (`lying`).
pub(in crate::entities) fn urgent_option(
    mob: &Mob,
    level: &Level,
    lying: &[Lying],
    (def, grimoire): (&BehaviourDef, &Grimoire),
    (enemy, pressed): (bool, bool),
    tick: u64,
) -> Option<Scored> {
    let taking = matches!(mob.doing, Doing::Taking { .. }) && enemy;
    let fighting = enemy_of(&mob.doing).is_some() || taking;
    if !fighting
        || mob.penned
        || mob.peaceful()
        || mob.is_guard()
        || !def.desires.contains(&Desire::Potions)
    {
        return None;
    }
    let need = needs_potion(mob, grimoire, pressed, tick)?;
    let bag = (lying.iter())
        .filter(|bag| cells_apart(mob.position, bag.at.cell()) <= URGENT_WITHIN)
        .filter(|bag| bag.items.iter().any(|item| heals_now(mob, item, tick)))
        .filter(|bag| sees_cell(mob, level, bag.at.cell()))
        .min_by_key(|bag| (mob.spot.distance_squared(bag.at), bag.at))?;
    Some(Scored {
        choice: Choice::Take(bag.at),
        score: need,
    })
}
