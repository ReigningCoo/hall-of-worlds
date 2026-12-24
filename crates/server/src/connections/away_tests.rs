//! What waits for a player who is logged out (owner): a deadly poison.

use shared::fungus::{Eater, Fungi, eating};
use shared::world::WorldSeed;

use super::tests::TestClient;
use crate::ServerWorld;
use crate::storage::{Storage, tests::TestFolder};

#[test]
fn a_deadly_poison_waits_until_they_come_back() {
    const AWAY: u64 = 1_000_000;
    let folder = TestFolder::new();
    let seed = WorldSeed::new(1);
    let open = || ServerWorld::open(seed, Storage::in_folder(&folder.0, seed.id())).unwrap();
    let mut test = TestClient::of(open());
    let tick = test.world.action_clock.ticks();
    let eater = Eater {
        most_health: 20,
        easy: false,
    };
    let effects = eating(Fungi::built_in().get("death_cap").unwrap(), tick, eater);
    let (sheet, situation) = test.client.sheet_and_situation();
    sheet.lay_on(effects, false, situation, tick);
    // Saved some time before they leave, with nothing changed since.
    test.client.save(&mut test.world);
    test.client.unsaved = false;
    test.world.action_clock.advance(50);
    let starts = |test: &TestClient| -> Vec<u64> {
        (test.client.sheet.later.0.iter())
            .map(|pending| pending.effect.start)
            .collect()
    };
    let before = starts(&test);
    assert_eq!(before.len(), 2);

    let world = test.leave();
    world.storage.finish_writing();
    world.action_clock.advance(AWAY);
    let test = TestClient::of(world);
    let waited: Vec<u64> = before.iter().map(|start| start + AWAY).collect();
    assert_eq!(starts(&test), waited);
}
