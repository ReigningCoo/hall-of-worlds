//! What the colony's net (`net`) is told, each a whole number from 0 to 1000,
//! in this order: a bias; its breed's scouting, foraging, protecting and
//! recruitment, and defence (queen, nest, member); its members and soldiers'
//! share; an intruder within its defence and how far from the queen; how many
//! enemies its members see and the nearest's distance from the queen; an
//! alarm, a trail; which expansion its weights rolled (guard, forage, expand).

use shared::behaviour::Defence;

use super::net::COLONY_INPUTS;
use super::pick::Colony;

/// What the colony counts of itself and its members' sight as it decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Count {
    pub members: u32,
    pub soldiers: u32,
    /// Creatures not friendly to it that any member sees.
    pub seen: u32,
    /// How far the nearest of them is from the queen's home, in cells.
    pub nearest: Option<i64>,
}

/// Cells as an input: 20 cells or more (or none) is 1000.
fn cells(apart: Option<i64>) -> i32 {
    apart.map_or(1000, |apart| (apart * 50).clamp(0, 1000) as i32)
}

fn flag(on: bool) -> i32 {
    if on { 1000 } else { 0 }
}

/// The colony's inputs; `rolled` is the expansion its weights rolled (0
/// guard, 1 forage, 2 expand).
pub(crate) fn colony_inputs(colony: &Colony, count: &Count, rolled: usize) -> [i32; COLONY_INPUTS] {
    let w = colony.weights;
    let percent = |value: u8| i32::from(value.min(100)) * 10;
    let defence = match colony.defence {
        Defence::Queen => 0,
        Defence::Nest => 500,
        Defence::Member => 1000,
    };
    let soldiers = (count.soldiers * 1000)
        .checked_div(count.members)
        .unwrap_or(0);
    let queen = colony.queen_at.unwrap_or_default();
    let intruder = colony
        .intruder
        .map(|(_, at)| (at.0 - queen.0).abs().max((at.1 - queen.1).abs()));
    [
        1000,
        percent(w.scouting),
        percent(w.foraging),
        percent(w.protecting),
        percent(w.recruitment),
        defence,
        (count.members * 40).min(1000) as i32,
        soldiers as i32,
        flag(colony.intruder.is_some()),
        cells(intruder),
        (count.seen * 250).min(1000) as i32,
        cells(count.nearest),
        flag(colony.alarm.is_some()),
        flag(colony.trail.is_some()),
        flag(rolled == 0),
        flag(rolled == 1),
        flag(rolled == 2),
    ]
}
