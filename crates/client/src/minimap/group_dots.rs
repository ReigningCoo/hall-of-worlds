//! The player's group mates on the maps' marks layer (groups plan PR 6): a dot
//! in the group's colour for each mate the server says is on the player's own
//! level or world map (`common::OwnGroup::places`), over everyone else's dots,
//! or an arrowhead at the edge pointing to one off the map, drawn as the
//! followed quest's dots are (`quest_dots`). Only on the player's floor.

use super::others::near_way_round;
use super::overlay::Under;
use super::quest_dots::QuestMarks;
use crate::common::OwnGroup;

/// Group mates' colour (Claude's choice): a purple apart from the colours of
/// how others feel (white, green, blue, red) and the quests' gold.
pub(super) const GROUP_RGB: [u8; 3] = [0xbb, 0x66, 0xff];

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
