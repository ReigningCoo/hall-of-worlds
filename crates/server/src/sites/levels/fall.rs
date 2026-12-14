//! Falling through a trapdoor (traps plan PR 8): down to the level below
//! (the one the level's stairs down lead to), landing on the same cell if
//! there is footing there, else where that level is arrived on. In the
//! wilderness, or with no level below, nothing happens.

use shared::site::{Exit, StairsDirection};

use super::super::{Arrival, Place, leave};
use super::{NewVisit, enter_level};
use crate::ServerWorld;
use crate::connections::Client;

/// Drops the player to the level below theirs. Whether they are still
/// connected.
pub(in crate::sites) fn fall_through(client: &mut Client, world: &mut ServerWorld) -> bool {
    let Some(visit) = &client.visit else {
        return true;
    };
    if visit.is_wilderness() {
        return true;
    }
    let below =
        (visit.level.stairs.iter()).find_map(|stairs| match (stairs.direction, stairs.to) {
            (StairsDirection::Down, Exit::Level(index)) => Some(index),
            _ => None,
        });
    let Some(below) = below else {
        return true;
    };
    let at = visit.spot();
    leave(client, world);
    let Some(visit) = client.visit.take() else {
        return true;
    };
    let from_wilderness = visit.came_from_wilderness();
    let id = visit.id;
    let Place::Site { poi, site, .. } = visit.place else {
        return true;
    };
    client.unsaved = true;
    let new = NewVisit {
        poi,
        id,
        site: *site,
        from_wilderness,
    };
    enter_level(client, world, new, below, Arrival::At(at), false)
}
