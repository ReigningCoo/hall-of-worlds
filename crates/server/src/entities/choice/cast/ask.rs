//! `CastAsk`: a cast a mob chose in its turn, begun by the server once every
//! level has had its turn (`start_casts`), as its spells are kept apart from
//! its level's mobs (`connections::cast::MobCasts`).

use bevy::log::debug;
use shared::id::Id;
use shared::skill::Skills;
use shared::spell::Spell;

use crate::ServerWorld;
use crate::storage::SiteId;

/// A mob's chosen cast: the spell, the skills it casts with, and at whom.
#[derive(Clone, Debug)]
pub(in crate::entities) struct CastAsk {
    pub mob: Id,
    pub spell: Spell,
    pub skills: Skills,
    pub at: Id,
}

/// Begins every cast chosen this tick, each on its mob's level.
pub(in crate::entities) fn start_casts(
    world: &mut ServerWorld,
    asks: Vec<((SiteId, u32), CastAsk)>,
) {
    for (place, ask) in asks {
        let begun = crate::connections::cast::start_mob_cast(
            world,
            (place, ask.mob),
            (ask.spell, ask.skills),
            Some(ask.at),
        );
        if let Err(why) = begun {
            debug!("{:?} didn't begin its spell: {why:?}", ask.mob);
        }
    }
}
