//! A Saved Area's mobs: spawned as its file has them, numbered in order,
//! each with its gear and where it stood.

use shared::mob::Spawn;
use shared::saved_area::SavedArea;

use crate::entities::Doing;
use crate::ids::new_id;
use crate::storage::{LevelSave, MobRecord, SavedMob};

/// The mobs of level `index`, as spawns numbered from 0 in the file's order
/// (a hand-written file's may all be 0).
pub(super) fn spawns(area: &SavedArea, index: u32) -> Vec<Spawn> {
    let Some(level) = area.levels.get(index as usize) else {
        return Vec::new();
    };
    (level.mobs.iter().enumerate())
        .map(|(number, mob)| Spawn {
            number: number as u32,
            ..mob.spawn.clone()
        })
        .collect()
}

/// Gives the mobs of level `index` their ids, gear and places in its save,
/// so they are made as the file has them when it is populated.
pub(super) fn keep_mobs(area: &SavedArea, index: u32, save: &mut LevelSave) {
    let Some(level) = area.levels.get(index as usize) else {
        return;
    };
    for (number, mob) in level.mobs.iter().enumerate() {
        let id = new_id();
        save.mobs.insert(number as u32, id);
        let record = MobRecord {
            carried: mob.carried.clone(),
            gear: mob.gear.clone(),
            ..Default::default()
        };
        save.records.insert(id, record);
        let spot = mob.spot();
        let at = SavedMob {
            position: spot.cell(),
            spot: Some(spot),
            doing: Doing::Idle,
        };
        save.unsettled.insert(number as u32, at);
    }
}
