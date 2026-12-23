//! How hurt someone is is told as they come into view.

use shared::creature::CreatureKind;
use shared::mob::HealthSeen;
use shared::protocol::ServerMessage;
use shared::vitals::Points;

use super::tests::beside_a_mob;
use crate::connections::tests::TestClient;

/// How hurt the wolf beside the player is told to be, seen afresh.
fn told(test: &mut TestClient) -> HealthSeen {
    test.client.seen_entities.clear();
    let answers = test.send(&[]);
    let seen = answers.iter().find_map(|answer| match answer {
        ServerMessage::EntitySeen(look) if look.kind == CreatureKind::Wolf => Some(look.health),
        _ => None,
    });
    seen.expect("the wolf is in sight")
}

#[test]
fn a_hurt_mob_coming_into_view_is_told_as_hurt() {
    let mut test = beside_a_mob(CreatureKind::Wolf, 2);
    assert_eq!(told(&mut test), HealthSeen::FULL);
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let wolf = &mut population.mobs[0];
    let limits = wolf.limits();
    wolf.vitals.hurt(Points::whole(3), limits, tick, 0);
    let hurt = told(&mut test);
    assert!(hurt.left < 1000, "{hurt:?}");
    assert!(hurt.calm_in > 0, "hurt a moment ago, so not refilling yet");
}
