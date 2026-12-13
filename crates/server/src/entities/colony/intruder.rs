//! Whom a colony turns on: anyone not friendly to it that one of its members
//! can see, within its breed's defence (`Defence`): near the queen, near the
//! nest, or near any member at all.

use shared::behaviour::Defence;
use shared::dungeon::{Level, line_is_clear};
use shared::id::Id;
use shared::sheet::Feeling;

use super::super::{Mob, Spot, cells_apart};

/// How near the queen's home someone must come for a breed defending only
/// her, in cells: her chamber and a little round it.
pub(crate) const QUEEN_REACH: i64 = 6;
/// How near the queen's home for a breed defending its nest, in cells.
pub(crate) const NEST_REACH: i64 = 12;
/// How near any member for a breed defending each member, in cells.
pub(crate) const MEMBER_REACH: i64 = 3;

/// The intruder nearest its queen (or the member who sees them, for a breed
/// defending every member) among `creatures`, as `members` see them.
pub(crate) fn intruder(
    members: &[&Mob],
    creatures: &[Spot],
    level: &Level,
    (defence, queen_at): (Defence, (i64, i64)),
) -> Option<(Id, (i64, i64))> {
    let mut best: Option<(i64, Id, (i64, i64))> = None;
    for member in members {
        let sees = member.kind.senses().sight_range();
        for spot in creatures {
            if !matches!(
                member.feeling_towards(spot),
                Feeling::Neutral | Feeling::Unfriendly
            ) {
                continue;
            }
            let from = match defence {
                Defence::Queen | Defence::Nest => queen_at,
                Defence::Member => member.position,
            };
            let reach = match defence {
                Defence::Queen => QUEEN_REACH,
                Defence::Nest => NEST_REACH,
                Defence::Member => MEMBER_REACH,
            };
            let apart = cells_apart(spot.position, from);
            if apart > reach || best.is_some_and(|(nearest, _, _)| nearest <= apart) {
                continue;
            }
            let seen = cells_apart(member.position, spot.position) <= sees
                && line_is_clear(level, member.position, spot.position);
            if seen {
                best = Some((apart, spot.id, spot.position));
            }
        }
    }
    best.map(|(_, id, at)| (id, at))
}
