//! Scavenging (`scavenge`): jackals going for a body with meat on it and
//! eating a cut off it; others passing it by.

use shared::butchery::{Condition, Corpse};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::id::Id;
use shared::livestock::{Carcass, Stage};
use shared::protocol::CorpseLook;
use shared::spot::Spot;

use super::super::Doing;
use super::super::tests::{beside_a_mob, player, run, the_mob};
use crate::connections::tests::TestClient;
use crate::corpses::CorpseSave;

fn body() -> Id {
    Id::for_test(77)
}

/// A `kind` (mob 0) 4 cells east of a player it pays no heed to (god mode),
/// with an antelope's body between them.
fn by_a_body(kind: CreatureKind) -> (TestClient, Spot) {
    let mut test = beside_a_mob(kind, 4);
    test.client.god_mode = true;
    let (x, y) = player(&test);
    let at = Spot::middle_of((x + 2, y));
    let animal = Carcass::of_kind(CreatureKind::Antelope).expect("antelope");
    let corpse = Corpse::new(&animal, body(), 60_000, Condition::default());
    let look = CorpseLook {
        id: body(),
        kind: CreatureKind::Antelope,
        gender: Gender::Female,
        appearance: Default::default(),
        stage: Stage::Adult,
        heading: Default::default(),
        at,
        loot: false,
        parts: false,
        alive: false,
        void: false,
    };
    let (site, index) = *test.world.populations.0.keys().next().unwrap();
    let level = test.world.site_mut(site).levels.entry(index).or_default();
    level.corpses.insert(
        body(),
        CorpseSave {
            corpse,
            look,
            died: 0,
            snared_until: None,
        },
    );
    (test, at)
}

/// The cuts of meat left on the body.
fn meat_left(test: &mut TestClient) -> usize {
    let (site, index) = *test.world.populations.0.keys().next().unwrap();
    let level = &test.world.site(site).levels[&index];
    let body = &level.corpses[&body()].corpse;
    body.parts
        .iter()
        .filter(|part| part.piece.is_meat())
        .count()
}

#[test]
fn a_jackal_goes_for_a_body_and_eats_a_cut_off_it() {
    let (mut test, at) = by_a_body(CreatureKind::Jackal);
    let before = meat_left(&mut test);
    assert!(before > 0);
    run(&mut test, 1);
    let jackal = the_mob(&test);
    assert!(
        matches!(jackal.doing, Doing::Taking { at: body, .. } if body == at),
        "{:?}",
        jackal.doing
    );
    let mut eaten = false;
    for _ in 0..200 {
        run(&mut test, 1);
        if matches!(the_mob(&test).doing, Doing::Eating { .. }) {
            eaten = true;
            break;
        }
    }
    assert!(eaten, "{:?}", the_mob(&test).doing);
    assert_eq!(meat_left(&mut test), before - 1);
}

#[test]
fn a_kobold_passes_a_body_by() {
    let (mut test, _) = by_a_body(CreatureKind::Kobold);
    let before = meat_left(&mut test);
    run(&mut test, 100);
    assert!(!matches!(
        the_mob(&test).doing,
        Doing::Taking { .. } | Doing::Eating { .. }
    ));
    assert_eq!(meat_left(&mut test), before);
}
