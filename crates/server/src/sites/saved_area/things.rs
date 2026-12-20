//! A level's things between its save (`LevelSave`) and a Saved Area's
//! (`SavedThings`), both ways.

use shared::saved_area::{SavedThings, TreeState};

use crate::storage::{LevelSave, SpotMap, TreeSave};

/// What lies on and in a level, as its save keeps it. Pieces made with the
/// developer tools are left out: they are in the level's furniture already.
pub(super) fn things_of(save: &LevelSave) -> SavedThings {
    SavedThings {
        ground: save.ground.0.clone(),
        doors: save.doors.clone(),
        traps: save.traps.clone().unwrap_or_default(),
        benches: save.benches.clone(),
        racks: save.racks.clone(),
        bottle_racks: save.bottle_racks.clone(),
        bars: save.bars.clone(),
        fireplaces: save.fireplaces.clone(),
        stores: save.stores.clone(),
        made_benches: Vec::new(),
        campfires: save.campfires.clone(),
        plants_picked: save.plants_picked.clone(),
        trees: (save.trees.iter())
            .map(|(&at, tree)| {
                let state = TreeState {
                    damage: tree.damage,
                    felled: tree.felled,
                };
                (at, state)
            })
            .collect(),
    }
}

/// A level's save starting with exactly `things`: its locks, traps, benches'
/// tools, racks and cellar marked as placed already, so nothing is rolled on
/// top of what the file has.
pub(super) fn save_of(things: &SavedThings) -> LevelSave {
    LevelSave {
        ground: SpotMap(things.ground.clone()),
        doors: things.doors.clone(),
        locks_placed: true,
        traps: Some(things.traps.clone()),
        cellar_stocked: true,
        benches: things.benches.clone(),
        benches_stocked: true,
        furnishings_stocked: true,
        racks: things.racks.clone(),
        bottle_racks: things.bottle_racks.clone(),
        bars: things.bars.clone(),
        fireplaces: things.fireplaces.clone(),
        stores: things.stores.clone(),
        made_benches: things.made_benches.clone(),
        campfires: things.campfires.clone(),
        plants_picked: things.plants_picked.clone(),
        trees: (things.trees.iter())
            .map(|(&at, tree)| {
                let save = TreeSave {
                    damage: tree.damage,
                    felled: tree.felled,
                };
                (at, save)
            })
            .collect(),
        ..Default::default()
    }
}

/// How many things are kept: bags, pieces holding something, doors, traps,
/// campfires, plants picked and trees chopped.
pub(super) fn count(things: &SavedThings) -> u32 {
    let held = things.benches.len()
        + things.racks.len()
        + things.bottle_racks.len()
        + things.bars.len()
        + things.fireplaces.len()
        + things.stores.len();
    let marks = things.campfires.len() + things.plants_picked.len() + things.trees.len();
    let total = things.ground.len() + things.doors.len() + things.traps.len() + held + marks;
    total as u32
}
