//! The player's group mates on the maps' marks layer (groups plan PR 6): a dot
//! in the group's colour for each mate the server says is on the player's own
//! level or world map (`common::OwnGroup::places`), over everyone else's dots,
//! or an arrowhead at the edge pointing to one off the map, drawn as the
//! followed quest's dots are (`quest_dots`). Only on the player's floor.
//! Companions seen (anyone's, companions plan PR 3) are dots of their own
//! colour the same way (`companion_marks`).

use super::others::near_way_round;
use super::overlay::Under;
use super::quest_dots::QuestMarks;
use bevy::prelude::*;

use crate::common::{Companioned, MapPosition, Other, OwnGroup};

/// Group mates' colour (Claude's choice): a purple apart from the colours of
/// how others feel (white, green, blue, red) and the quests' gold.
pub(super) const GROUP_RGB: [u8; 3] = [0xbb, 0x66, 0xff];

/// Companions' colour (Claude's choice): a teal apart from the others.
pub(super) const COMPANION_RGB: [u8; 3] = [0x2e, 0xe6, 0xc8];

/// Companions seen, as their tokens are placed (`MapPosition`, cells on a
/// level), the near way round the planet from the player, in a set order.
pub(super) fn companion_marks(
    seen: &Query<&MapPosition, (With<Other>, With<Companioned>)>,
    player: (f64, f64),
    under: &Under,
) -> QuestMarks {
    if under.other_floor.is_some() {
        return QuestMarks::default();
    }
    let mut places: Vec<(i64, i64)> = (seen.iter())
        .map(|at| (near_way_round(at.x, player.0, under.wrap), at.y))
        .collect();
    places.sort_unstable();
    QuestMarks {
        rgb: COMPANION_RGB,
        places,
    }
}

/// The mates' places on the map, the near way round the planet from the
/// player, in a set order so they can be compared with the last. On a level
/// the server's units become the cell they are in, as other dots are placed.
pub(super) fn group_marks(
    group: &OwnGroup,
    player: (f64, f64),
    under: &Under,
    world_map: bool,
) -> QuestMarks {
    if under.other_floor.is_some() {
        return QuestMarks::default();
    }
    let mates = group.places.iter().filter(|(id, _)| Some(**id) != group.me);
    let mut places: Vec<(i64, i64)> = mates
        .map(|(_, spot)| match world_map {
            true => (spot.x, spot.y),
            false => spot.cell(),
        })
        .map(|(x, y)| (near_way_round(x, player.0, under.wrap), y))
        .collect();
    places.sort_unstable();
    QuestMarks {
        rgb: GROUP_RGB,
        places,
    }
}

#[cfg(test)]
mod tests;
