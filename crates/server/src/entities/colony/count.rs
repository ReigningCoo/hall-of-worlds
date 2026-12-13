//! What a colony counts of itself as it decides, for its net (`inputs`):
//! its members and soldiers, and the creatures not friendly to it that any
//! member sees, with the nearest to its queen's home.

use std::collections::BTreeSet;

use shared::behaviour::Caste;
use shared::dungeon::{Level, line_is_clear};
use shared::sheet::Feeling;

use super::super::{Mob, Spot, cells_apart};
use super::inputs::Count;

/// `members` counted, with whom they see among `creatures` on `level`.
pub(crate) fn count(
    members: &[&Mob],
    creatures: &[Spot],
    level: &Level,
    queen_at: Option<(i64, i64)>,
) -> Count {
    let soldiers = (members.iter())
        .filter(|mob| {
            mob.hive
                .is_some_and(|member| member.caste == Caste::Soldier)
        })
        .count();
    let mut seen = BTreeSet::new();
    let mut nearest: Option<i64> = None;
    for spot in creatures {
        let sees = |member: &&&Mob| {
            let unfriendly = matches!(
                member.feeling_towards(spot),
                Feeling::Neutral | Feeling::Unfriendly
            );
            unfriendly
                && cells_apart(member.position, spot.position) <= member.kind.senses().sight_range()
                && line_is_clear(level, member.position, spot.position)
        };
        if !members.iter().any(|member| sees(&member)) {
            continue;
        }
        seen.insert(spot.id);
        if let Some(queen) = queen_at {
            let apart = cells_apart(spot.position, queen);
            nearest = Some(nearest.map_or(apart, |was| was.min(apart)));
        }
    }
    Count {
        members: members.len() as u32,
        soldiers: soldiers as u32,
        seen: seen.len() as u32,
        nearest,
    }
}
