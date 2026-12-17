//! Mobs' choices (mob behaviour plan PR 2): one scorer in place of separate
//! rules. Each creature a mob sees gives it options (attack, come over, guard
//! against, keep away), scored by its race's drives (`shared::behaviour`);
//! morale adds fleeing from enemies when hurt or outnumbered; the best wins,
//! but only by a margin over what it is doing already. Every mob's choice is
//! worked out from where everyone stood at the start of the tick, before any
//! of them moves.

mod cast;
mod choose;
mod drink;
mod fire;
mod guard_up;
mod morale;
mod option;
mod score;
mod seen;
mod ways;
mod zigzag;

pub(crate) use cast::CastMemory;
pub(super) use cast::{CastTurn, cast_turn, heal_reserve, kept_of, players_hurt, start_casts};
pub(super) use choose::{after_harm, choose, hurt};
pub(crate) use drink::DrinkMemory;
pub(super) use drink::{drink_turn, enemy_of, heals_now, make_drinks, needs_potion, potions_of};
pub(super) use fire::{fires_by_place, near_fire, with_fire};
pub(super) use guard_up::defend_turn;
pub(crate) use option::{Choice, Scored, Scores};
#[cfg(test)]
pub(super) use seen::wants;
pub(super) use seen::{Other, Seen, Wants, friends_seen, others_of};
pub(crate) use ways::Ways;
pub(super) use zigzag::zigzag;

#[cfg(test)]
mod guard_up_tests;
#[cfg(test)]
mod tests;
