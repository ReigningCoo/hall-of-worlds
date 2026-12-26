//! Extinguish through a connected client: a campfire faced put out, its
//! Ash and unburnt kindling left on the ground at its cell.

use shared::ability::Ability;
use shared::campfire::{extinguish_ticks, feed_ticks, light_ticks};
use shared::facing::Heading;
use shared::id::Id;
use shared::item::{ItemKind, StackLimits};
use shared::material::Material;
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::woodcutting::new_kindling;

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// A player in a castle facing a fire of three pieces of pine to the east.
fn by_a_fire() -> TestClient {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let visit = test.client.visit.as_mut().unwrap();
    let at = visit.room_to_walk_east(2);
    visit.move_for_test(at);
    let kindling = new_kindling(Material::Pine, 3, Id::for_test(5), None);
    let stand_ins = &mut shared::id::stand_ins();
    (test.client.inventory)
        .give(kindling, StackLimits::NONE, stand_ins)
        .unwrap();
    (test.client.sheet.abilities).learn_from(&test.client.inventory);
    test.send(&[ClientMessage::Face(Heading::EAST)]);
    for ticks in [light_ticks(), feed_ticks(), feed_ticks()] {
        test.send(&[ClientMessage::UseAbility {
            ability: Ability::MakeCampfire,
            target: None,
        }]);
        run(&mut test, ticks + 1, false);
        sync(&mut test);
    }
    assert_eq!(test.client.inventory.count_of(ItemKind::Kindling), 0);
    test
}

fn sync(test: &mut TestClient) {
    crate::sites::sync_campfires(std::slice::from_mut(&mut test.client), &mut test.world);
}

/// Pieces of `kind` on the ground of the player's level.
fn on_ground(test: &mut TestClient, kind: ItemKind) -> u32 {
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index) = (visit.id(), visit.index());
    let ground = &test.world.site(site).levels[&index].ground;
    (ground.values().flatten())
        .filter(|item| item.kind == kind)
        .map(|item| item.count())
        .sum()
}

#[test]
fn a_fire_put_out_leaves_its_unburnt_kindling_and_ash() {
    let mut test = by_a_fire();
    let visit = test.client.visit.as_ref().unwrap();
    assert_eq!(visit.cells().campfires().count(), 1);
    received(&mut test);
    test.send(&[ClientMessage::Extinguish]);
    assert!(test.client.fight.pending.is_some(), "putting it out");
    run(&mut test, extinguish_ticks() + 1, false);
    assert!(received(&mut test).iter().any(|message| matches!(
        message,
        ServerMessage::AbilityLanded {
            landed: Landed::Extinguished { kindling: 2 },
            ..
        }
    )));
    sync(&mut test);
    let visit = test.client.visit.as_ref().unwrap();
    assert_eq!(visit.cells().campfires().count(), 0, "out");
    assert_eq!(on_ground(&mut test, ItemKind::Kindling), 2);
    assert_eq!(on_ground(&mut test, ItemKind::Ash), 1, "the piece burning");
    // Nothing left to put out.
    test.send(&[ClientMessage::Extinguish]);
    assert!(test.client.fight.pending.is_none());
}

#[test]
fn being_harmed_calls_putting_a_fire_out_off() {
    let mut test = by_a_fire();
    test.send(&[ClientMessage::Extinguish]);
    assert!(test.client.fight.pending.is_some(), "putting it out");
    assert!(test.client.stop_collecting(test.world.action_clock.ticks()));
    assert!(test.client.fight.pending.is_none());
    received(&mut test);
    run(&mut test, extinguish_ticks() + 1, false);
    let out = |message: &ServerMessage| {
        let ServerMessage::AbilityLanded { landed, .. } = message else {
            return false;
        };
        matches!(landed, Landed::Extinguished { .. })
    };
    assert!(!received(&mut test).iter().any(out));
    sync(&mut test);
    let visit = test.client.visit.as_ref().unwrap();
    assert_eq!(visit.cells().campfires().count(), 1, "still burning");
}
