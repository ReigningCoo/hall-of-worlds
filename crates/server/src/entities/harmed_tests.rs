//! Telling onlookers who was harmed (`ServerMessage::Harmed`).

use shared::id::Id;
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, ServerMessage};

use crate::combat::Harm;
use crate::connections::tests::TestClient;

/// A mob the player sees, in a castle: they stand beside it, facing it.
fn a_mob_in_sight(test: &mut TestClient) -> Id {
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::Castle,
        seed: 7,
        level: 0,
        ruin: 0,
    }]);
    let mob = test.world.populations.0.values().next().unwrap().mobs[0].clone();
    let beside = super::tests::next_to(test, mob.position);
    test.send(&[beside]);
    assert!(test.client.seen_entities.contains_key(&mob.id));
    mob.id
}

fn harmed(answers: &[ServerMessage]) -> Vec<(Id, u16)> {
    answers
        .iter()
        .filter_map(|answer| match answer {
            ServerMessage::Harmed { id, left, .. } => Some((*id, *left)),
            _ => None,
        })
        .collect()
}

#[test]
fn onlookers_are_told_who_was_harmed_unless_they_struck_or_took_the_blow() {
    let mut test = TestClient::new();
    let mob = a_mob_in_sight(&mut test);
    let me = test.client.entity_id();
    let someone_else = Id::for_test(1);
    test.world.harmed = vec![
        // Struck by someone else: told.
        Harm {
            id: mob,
            left: 700,
            told: [Some(someone_else), None],
            struck: None,
            harm: shared::vitals::Points::whole(1),
            critical: false,
            how: shared::combat::HarmKind::Blow,
        },
        // Struck by this player, who knows from `AbilityLanded`.
        Harm {
            id: mob,
            left: 600,
            told: [Some(me), None],
            struck: None,
            harm: shared::vitals::Points::whole(1),
            critical: false,
            how: shared::combat::HarmKind::Blow,
        },
        // Out of sight.
        Harm {
            id: Id::for_test(2),
            left: 500,
            told: [Some(someone_else), None],
            struck: None,
            harm: shared::vitals::Points::whole(1),
            critical: false,
            how: shared::combat::HarmKind::Blow,
        },
    ];
    let answers = test.send(&[]);
    assert_eq!(harmed(&answers), vec![(mob, 700)]);
    // Told once only.
    assert!(test.world.harmed.is_empty());
    assert!(harmed(&test.send(&[])).is_empty());
}

#[test]
fn a_poison_working_is_told_to_its_poisoner_too_with_how_much() {
    use shared::combat::HarmKind;
    use shared::creature::CreatureKind;
    use shared::vitals::Points;
    let mut test = TestClient::new();
    let mob = a_mob_in_sight(&mut test);
    let place = *test.world.populations.0.keys().next().unwrap();
    let by = super::Harmer {
        id: test.client.entity_id(),
        position: (0, 0),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: true,
        how: HarmKind::Magic,
    };
    let tick = test.world.action_clock.ticks();
    let harm = Points::whole(1);
    super::harm_mob(
        &mut test.world,
        (place, place.1),
        mob,
        harm,
        by.poisoning(),
        tick,
    );
    let told: Vec<_> = (test.send(&[]).iter())
        .filter_map(|answer| match answer {
            ServerMessage::Harmed {
                id,
                harm,
                critical,
                kind,
                struck,
                ..
            } => Some((*id, *harm, *critical, *kind, *struck)),
            _ => None,
        })
        .collect();
    assert_eq!(told, vec![(mob, harm, false, HarmKind::Poison, None)]);
}
