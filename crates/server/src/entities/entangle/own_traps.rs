//! Denizens keeping off their own traps (traps plan PR 9): before each mob's
//! turn, the cells of its level's traps it would set off and can't make safe
//! (`sites::traps::DenizenTraps`) are as good as taken for it, and its
//! distance maps go round them. A companion does so with those its owner
//! knows, and leaves a door shut whose trap they know (owner). Escorts and
//! The Way Inn's folk know none.

use shared::body::has_hands;
use shared::bonus::Source;
use shared::dungeon::Level;

use super::super::{Maps, Mob, Taken};
use crate::sites::traps::DenizenTraps;

impl Mob {
    /// One of its level's own, knowing the level's traps: not an escort, a
    /// companion or one of The Way Inn's folk.
    pub(crate) fn is_denizen(&self) -> bool {
        self.escort.is_none() && self.inn.is_none() && self.companion().is_none()
    }

    /// Under the Levitate spell, floating over what is stepped on.
    pub(crate) fn levitating(&self) -> bool {
        self.spells
            .is_under(Source::Spell(shared::spell::LEVITATING))
    }
}

/// What `mob` may step onto this turn: `taken` (or `feared`, if it keeps
/// further from a fire), and its own traps' cells if it is a denizen, which
/// its `maps` are told to go round too. `level` is its level now.
pub(in crate::entities) fn keeping_off(
    mob: &Mob,
    (traps, level): (Option<&DenizenTraps>, &Level),
    (taken, feared): (&Taken, Option<Taken>),
    maps: &mut Maps,
) -> Option<Taken> {
    let body = (mob.kind.def().weight, mob.levitating());
    let avoided = match (traps, mob.companion()) {
        (Some(traps), Some(tie)) => {
            let opens = has_hands(mob.kind).then_some(level);
            traps.avoided_with(tie.owner, body, opens)
        }
        (Some(traps), None) if mob.is_denizen() => traps.avoided(mob.id, body.0, body.1),
        _ => Default::default(),
    };
    if avoided.is_empty() {
        maps.keep_off(avoided);
        return feared;
    }
    let mut now = feared.unwrap_or_else(|| taken.clone());
    now.extend(avoided.iter().copied());
    maps.keep_off(avoided);
    Some(now)
}
