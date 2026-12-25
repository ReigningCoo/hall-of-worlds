//! What else is known of someone as they come into sight, on their `Other`: a staff
//! mark, a lantern's light, sneaking, flying, how old they are, an inn title, a void
//! skin, a boss's rank and look.

use bevy::prelude::*;
use shared::mob::EntityLook;

use super::boss_look;
use super::health_bars::Ranked;
use crate::common::{
    AtStage, Clickable, Flies, LANTERN_COLOUR, LightSource, Occupied, Sneaks, StaffMark, VoidSkin,
};

pub(super) fn mark(commands: &mut Commands, spawned: Entity, look: &EntityLook) {
    let mut spawned = commands.entity(spawned);
    spawned.insert(AtStage(look.stage));
    if let Some(mark) = &look.mark {
        spawned.insert(StaffMark(mark.shown().to_owned()));
    }
    if look.light > shared::dungeon::CARRIED_LIGHT {
        // A burning lantern: others see by it too.
        spawned.insert(LightSource {
            radius: look.light,
            colour: LANTERN_COLOUR,
            darkvision: 0,
        });
    }
    if look.sneaking {
        spawned.insert(Sneaks);
    }
    if let Some(flight) = look.flight {
        spawned.insert(Flies(flight));
    }
    if let Some(title) = &look.title {
        // The inn's folk: a click or tap talks to them (`talk`).
        spawned.insert((Occupied(title.occupation), Clickable));
    }
    if look.void {
        spawned.insert(VoidSkin);
    }
    if let Some(rank) = look.rank {
        spawned.insert(Ranked(rank));
    }
    if let Some(boss) = &look.boss {
        spawned.insert(boss_look::SeenBoss(boss.clone()));
    }
}
