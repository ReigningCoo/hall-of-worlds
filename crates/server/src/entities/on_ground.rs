//! Mobs' moves on a level's own ground: slower up and down slopes and through
//! shallows, by the same shared rule as players' (`movement::LevelWay`); a
//! swan on the water (`swim::paddles`) swims it as quickly as it walks.

use shared::dungeon::Level;
use shared::movement::{Gait, LevelWay};
use shared::relief::Relief;
use shared::spot::Spot;
use shared::swim::{in_water, paddles};

use super::Mob;
use super::swoop::dived;

/// What `mob`'s move from `was`, costing `cost` on flat dry ground, takes: by
/// this level's ground (`on_ground`), or less diving at someone (`swoop`).
pub(super) fn move_cost(
    mob: &Mob,
    (level, relief): (&Level, Option<&Relief>),
    was: Spot,
    cost: u32,
) -> u32 {
    let moved = (was, mob.spot);
    let cost = on_ground(level, relief, moved, (cost, paddles(mob.kind)));
    match was == mob.spot {
        true => cost,
        false => dived(mob, cost),
    }
}

/// What a mob's move from `from` to `to`, costing `cost` on flat dry ground
/// (squeezes and all), takes on this level's ground: `cost` in proportion to
/// what the ground makes of its length. A move two cells or more across is a
/// jump. Mobs have no movement skills yet.
fn on_ground(
    level: &Level,
    relief: Option<&Relief>,
    (from, to): (Spot, Spot),
    (cost, paddles): (u32, bool),
) -> u32 {
    let length = from.distance(to);
    if length == 0 || (paddles && in_water(level, from) && in_water(level, to)) {
        return cost;
    }
    let way = LevelWay {
        level,
        relief,
        terrain: None,
        gait: Gait::UNSKILLED,
    };
    let (a, b) = (from.cell(), to.cell());
    let jumped = (a.0 - b.0).abs().max((a.1 - b.1).abs()) > 1;
    (u64::from(cost) * way.cost(from, to, jumped) / length) as u32
}

#[cfg(test)]
mod tests;
