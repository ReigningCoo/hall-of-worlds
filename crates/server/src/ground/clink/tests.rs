use shared::item::{Item, ItemKind};
use shared::poi::PoiKind;
use shared::protocol::ClientMessage;

use super::*;
use crate::connections::tests::TestClient;
use crate::ids::new_id;

#[test]
fn only_what_lies_in_a_heap_of_coins_clinks() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::Castle,
        seed: 1,
        level: 0,
        ruin: 0,
    }]);
    let visit = test.client.visit.as_ref().unwrap();
    let (id, index, at) = (visit.id(), visit.index(), visit.spot());
    let coins = |count| Item {
        count,
        ..Item::new(new_id(), ItemKind::GoldCoin)
    };
    for (count, clinks) in [(5, false), (60, true)] {
        let lying = coins(count);
        let item = lying.id;
        let ground = &mut test
            .world
            .site_mut(id)
            .levels
            .entry(index)
            .or_default()
            .ground;
        ground.clear();
        crate::ground::lay_at(ground, at, [lying]);
        assert_eq!(heap_of(&test.client, &test.world, item).is_some(), clinks);
    }
}
