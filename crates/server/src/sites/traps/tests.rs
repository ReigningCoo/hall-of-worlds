use shared::item_form::ItemForm;
use shared::poi::PoiKind;
use shared::protocol::ClientMessage;
use shared::trap::SafetyKind;

use crate::connections::tests::TestClient;
use crate::storage::LevelSave;

fn entered(kind: PoiKind, seed: u64) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind,
        seed,
        level: 0,
        ruin: 0,
    }]);
    test
}

fn saved(test: &mut TestClient) -> &LevelSave {
    let visit = test.client.visit.as_ref().unwrap();
    &test.world.site(visit.id).levels[&visit.index]
}

#[test]
fn traps_are_placed_with_their_keys_on_the_levels_mobs() {
    let mut traps = 0;
    for seed in 1..16 {
        let mut test = entered(PoiKind::RockCave, seed);
        let saved = saved(&mut test);
        let placed = saved.traps.as_ref().expect("traps placed");
        traps += placed.len();
        let carried: Vec<_> = (saved.records.values())
            .flat_map(|record| &record.carried)
            .map(|item| item.form.clone())
            .collect();
        for trap in placed {
            if let Some(SafetyKind::Lock(lock)) = trap.safety.map(|s| s.kind) {
                assert!(carried.contains(&Some(ItemForm::key(lock))));
            }
        }
    }
    assert!(traps > 0, "no cave had a trap");
}

#[test]
fn towns_have_no_traps() {
    for seed in 1..4 {
        let mut test = entered(PoiKind::Village, seed);
        let saved = saved(&mut test);
        assert_eq!(saved.traps, Some(Vec::new()));
    }
}
