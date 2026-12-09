//! Finding secret doors: Identify (magic plan PR 13) finds every one within
//! `count` cells of where it lands; looking about (`Ability::Search`, hidden
//! pois plan PR 3) one at a time within touching distance. A door found is
//! known from then on, as one seen open is (`remember_doors`), and its cells
//! are sent again.

use shared::dungeon::Cell;
use shared::search::DOOR_REACH;

use super::super::update_sight;
use super::{changed_at, door_known, remember_doors_found};
use crate::connections::Client;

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
    let Some(visit) = &client.visit else {
        return Vec::new();
    };
    let (cx, cy) = visit.position();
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
        }
    }
    client.visit = Some(visit);
    if learnt {
        // Gone: noticed when its messages are next read.
        let _ = update_sight(client);
    }
    learnt
}
