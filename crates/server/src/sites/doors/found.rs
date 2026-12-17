//! Finding secret doors: Identify (magic plan PR 13) finds every one within
//! `count` cells of where it lands; looking about (`Ability::Search`, hidden
//! pois plan PR 3) one at a time within touching distance. A door found is
//! known from then on, as one seen open is (`remember_doors`), and its cells
//! are sent again; the finder's group mates learn it too (traps plan PR 5,
//! `connections::group::Found`).

use shared::door::Swing;
use shared::dungeon::Cell;
use shared::search::DOOR_REACH;

use super::super::update_sight;
use super::{changed_at, door_known, door_places, remember_doors_found};
use crate::connections::Client;
use crate::connections::group::Found;
use crate::storage::SiteId;

/// The caster finds the secret doors within `count` cells (at most 5) of
/// `cells` on their level. Whether they found any they didn't know.
pub(crate) fn find_secret_doors(client: &mut Client, cells: &[(i64, i64)], count: u32) -> bool {
    let Some(visit) = &client.visit else {
        return false;
    };
    let reach = i64::from(count.clamp(1, 5));
    let mut found = Vec::new();
    for &(cx, cy) in cells {
        for y in cy - reach..=cy + reach {
            for x in cx - reach..=cx + reach {
                let level = &visit.level.level;
                let secret = level.contains(x, y) && level.cell(x, y) == Cell::SecretDoor;
                if secret && visit.doors.contains_key(&(x, y)) && !found.contains(&(x, y)) {
                    found.push((x, y));
                }
            }
        }
    }
    learn_secret_doors(client, &found)
}

/// The secret doors within `DOOR_REACH` of the player's cell on their level
/// that they don't know of yet: what looking about may find.
pub(crate) fn unfound_secret_doors(client: &Client) -> Vec<(i64, i64)> {
    match &client.visit {
        Some(visit) => unfound_secret_doors_near(client, visit.position()),
        None => Vec::new(),
    }
}

/// The secret doors within touching distance of cell `(cx, cy)` of the
/// player's level that they don't know of yet: a pet sniffing about there
/// (companions plan PR 9) finds them for its owner.
pub(crate) fn unfound_secret_doors_near(client: &Client, (cx, cy): (i64, i64)) -> Vec<(i64, i64)> {
    let Some(visit) = &client.visit else {
        return Vec::new();
    };
    let level = &visit.level.level;
    let mut unfound = Vec::new();
    for y in cy - DOOR_REACH..=cy + DOOR_REACH {
        for x in cx - DOOR_REACH..=cx + DOOR_REACH {
            let secret = level.contains(x, y) && level.cell(x, y) == Cell::SecretDoor;
            if secret && visit.doors.contains_key(&(x, y)) && !door_known(client, visit, (x, y)) {
                unfound.push((x, y));
            }
        }
    }
    unfound
}

/// The player finds the secret doors at `found` on their level: remembered,
/// and their cells sent again. Whether they found any they didn't know.
pub(crate) fn learn_secret_doors(client: &mut Client, found: &[(i64, i64)]) -> bool {
    let Some(mut visit) = client.visit.take() else {
        return false;
    };
    let mut learnt = false;
    for &(x, y) in found {
        if remember_doors_found(client, &visit, (x, y)) {
            changed_at(&mut visit, x, y);
            learnt = true;
            if let Some(door) = visit.doors.get(&(x, y)) {
                let (places, swing) = (door_places(&visit, (x, y)), door.door.swing);
                client.found(Found::Door { places, swing });
            }
        }
    }
    client.visit = Some(visit);
    if learnt {
        // Gone: noticed when its messages are next read.
        let _ = update_sight(client);
    }
    learnt
}

/// A group mate found the secret door kept at `places`: the player remembers
/// it there too, and its cells are sent again if it is on their level.
pub(crate) fn learn_mates_door(
    client: &mut Client,
    places: &[(SiteId, u32, (i64, i64))],
    swing: Swing,
) {
    let mut changed = false;
    for &(id, index, at) in places {
        let doors = client.character.doors.entry(id).or_default();
        changed |= doors.entry(index).or_default().insert(at, swing) != Some(swing);
    }
    if !changed {
        return;
    }
    client.unsaved = true;
    let Some(mut visit) = client.visit.take() else {
        return;
    };
    let here: Vec<(i64, i64)> = (visit.doors.keys())
        .filter(|&&at| {
            door_places(&visit, at)
                .iter()
                .any(|place| places.contains(place))
        })
        .copied()
        .collect();
    for &(x, y) in &here {
        changed_at(&mut visit, x, y);
    }
    client.visit = Some(visit);
    if !here.is_empty() {
        // Gone: noticed when its messages are next read.
        let _ = update_sight(client);
    }
}
