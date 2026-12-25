//! The hireling boards' memory of who was hired, saved with the world
//! (companions follow-up PR 2): kept across a restart on the same day,
//! forgotten once that board's day has passed.

use shared::companion::board::{DAY_MINUTES, world_day};
use shared::poi::ChunkPos;
use shared::world::WorldSeed;

use super::note_hired;
use crate::ServerWorld;
use crate::storage::Storage;

const TOWN: ChunkPos = ChunkPos { x: 3, y: -4 };

/// A world saved in a folder of its own, opened again by `reopen`.
struct Saved {
    folder: std::path::PathBuf,
    seed: WorldSeed,
}

impl Saved {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("how-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        Self {
            folder,
            seed: WorldSeed::new(1),
        }
    }

    fn open(&self) -> ServerWorld {
        let storage = Storage::in_folder(&self.folder, self.seed.id());
        ServerWorld::open(self.seed, storage).unwrap()
    }
}

impl Drop for Saved {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn today(world: &ServerWorld) -> u64 {
    world_day(world.minutes().max(0.0) as u64)
}

#[test]
fn a_hire_is_kept_on_the_same_day() {
    let saved = Saved::new("hired-kept");
    let mut world = saved.open();
    let day = today(&world);
    note_hired(&mut world, TOWN, 7, (day, 2));
    assert!(world.save_soon, "whoever hired them is saved too");
    drop(world);
    let world = saved.open();
    assert_eq!(today(&world), day, "still the same day");
    assert!(world.quests.hired.contains(&(TOWN, 7, day, 2)));
}

#[test]
fn a_hire_is_forgotten_once_its_day_has_passed() {
    let saved = Saved::new("hired-gone");
    let mut world = saved.open();
    let day = today(&world);
    note_hired(&mut world, TOWN, 7, (day, 2));
    let later = world.minutes() + DAY_MINUTES as f64;
    world.set_time(Some(later), None);
    drop(world);
    let world = saved.open();
    assert!(today(&world) > day);
    assert!(world.quests.hired.is_empty());
}
