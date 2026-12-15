use shared::clearance::Footing;
use shared::creature::CreatureKind;

use super::super::super::tests::beside_a_mob;
use crate::connections::tests::TestClient;

fn first(test: &mut TestClient) -> &mut super::super::super::Mob {
    &mut test.world.populations.0.values_mut().next().unwrap().mobs[0]
}

#[test]
fn walkers_and_flyers_are_no_swimmers() {
    // No kind swims until the fish come (Bestiary plan PR 20); every mob's
    // body for reaching says so, and its mover keeps it off the water.
    for kind in [CreatureKind::Wolf, CreatureKind::Pigeon] {
        let mut test = beside_a_mob(kind, 2);
        let mob = first(&mut test);
        assert!(!mob.swims(), "{kind:?}");
        assert_ne!(mob.mover().1, Footing::Aquatic);
        let body = mob.body(None);
        assert!(!body.swims && body.at == mob.spot && body.size == mob.size());
    }
}
