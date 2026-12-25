//! Dying by difficulty: what is dropped where they fell, and Ironman's
//! characters marked to be deleted.

use shared::creature::CreatureKind;
use shared::difficulty::Difficulty;
use shared::item::{Item, ItemKind};
use shared::protocol::ServerMessage;
use shared::vitals::{Points, Vital};

use super::tests::{beside, run};
use crate::connections::tests::TestClient;

/// A player on this difficulty killed by a kobold beside them: what lay where
/// they fell, and what they were told.
fn killed_on(difficulty: Difficulty) -> (TestClient, Vec<Item>, Vec<ServerMessage>) {
    let (mut test, _) = beside(CreatureKind::Kobold);
    test.client.difficulty = Some(difficulty);
    let visit = test.client.visit.as_ref().unwrap();
    let (site, level, at) = (visit.id(), visit.index(), visit.spot());
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    let left = test.client.sheet.vitals.at(Vital::Health, limits, tick);
    let harm = Points(left.milli().saturating_sub(1));
    test.client.sheet.vitals.hurt(harm, limits, tick, 0);
    run(&mut test, 80, true);
    assert!(test.client.visit.is_none(), "killed, on the way to bed");
    let ground = test
        .world
        .site(site)
        .levels
        .get(&level)
        .and_then(|saved| saved.ground.get(&at))
        .cloned()
        .unwrap_or_default();
    let told: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    (test, ground, told)
}

fn worn_kinds(test: &TestClient) -> Vec<ItemKind> {
    test.client
        .inventory
        .worn
        .iter()
        .map(|item| item.kind)
        .collect()
}

#[test]
fn normal_keeps_everything() {
    let (test, ground, told) = killed_on(Difficulty::Normal);
    assert!(ground.is_empty());
    assert_eq!(test.client.inventory.worn.len(), 4, "their first clothes");
    assert!(!test.client.died_for_good);
    assert!(told.contains(&ServerMessage::Killed { permanent: false }));
}

#[test]
fn hard_keeps_only_skin_clothes() {
    let (test, ground, told) = killed_on(Difficulty::Hard);
    // Underclothes stay on (owner, 2026-11-09): wearing better ones is the player's choice.
    assert_eq!(worn_kinds(&test), vec![ItemKind::Shirt, ItemKind::Braies]);
    let mut dropped: Vec<_> = ground.iter().map(|item| item.kind).collect();
    dropped.sort_by_key(|kind| format!("{kind:?}"));
    assert_eq!(dropped, vec![ItemKind::Shoes, ItemKind::Trousers]);
    assert!(!test.client.died_for_good);
    assert!(told.contains(&ServerMessage::Killed { permanent: false }));
}

#[test]
fn ironman_drops_everything_and_is_to_be_deleted() {
    let (test, ground, told) = killed_on(Difficulty::Ironman);
    assert!(test.client.inventory.worn.is_empty());
    assert_eq!(ground.len(), 4, "their first clothes");
    assert!(test.client.died_for_good);
    assert!(told.contains(&ServerMessage::Killed { permanent: true }));
}

#[test]
fn ironman_is_deleted_once_the_mobs_turn_is_done() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;

    let (mut test, _, _) = killed_on(Difficulty::Ironman);
    let old = test.client.character_id;
    let seed = test.world.seed;
    let world = std::mem::replace(&mut test.world, crate::ServerWorld::new(seed));
    let mut app = World::new();
    let mut connections = crate::Connections::default();
    connections.clients.push(test.client);
    app.insert_resource(connections);
    app.insert_resource(crate::ServerWorlds::with_home(world));
    app.insert_resource(crate::ServerOptions::default());
    app.run_system_once(crate::connections::run_mobs).unwrap();
    let connections = app.remove_resource::<crate::Connections>().unwrap();
    let client = &connections.clients[0];
    assert_ne!(client.character_id, old);
    assert!(!client.died_for_good);
    assert_eq!(client.phase, crate::connections::Phase::Choosing);
    let told: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    assert!(told.iter().any(|message| matches!(
        message,
        ServerMessage::Characters { list, can_create: true, .. } if list.is_empty()
    )));
}

#[test]
fn a_spell_begun_ends_with_its_caster_who_can_cast_again() {
    use shared::protocol::{ClientMessage, SpellbookAsk};
    use shared::spell::{SpellKey, heal_spell};

    let (mut test, _) = beside(CreatureKind::Kobold);
    let heal = heal_spell();
    let ask = ClientMessage::Spellbook(SpellbookAsk::Cast {
        spell: SpellKey::of(&heal),
        target: None,
    });
    let began = |told: &[ServerMessage]| {
        (told.iter()).any(|message| matches!(message, ServerMessage::AbilityStarted { .. }))
    };
    assert!(began(&test.send(std::slice::from_ref(&ask))));
    let tick = test.world.action_clock.ticks();
    super::struck::killed(&mut test.client, &mut test.world, tick);
    let told: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    assert!(told.contains(&ServerMessage::CastEnded));
    // In their bed, whole again and rested.
    test.send(&[]);
    test.world.action_clock.advance(400);
    assert!(began(&test.send(&[ask])));
}

#[test]
fn dying_ends_what_was_laid_on_them() {
    use shared::bonus::{Effect, EndsOn, Source};
    use shared::spell::{FRIGHTENED, HASTED};

    let (mut test, _) = beside(CreatureKind::Kobold);
    let laid = |source| Effect {
        source,
        bonuses: Vec::new(),
        start: 0,
        end: Some(1_000_000),
        ends_on: EndsOn::NOTHING,
    };
    let coated = Source::Coated(shared::coating::Wound::Draining);
    let sheet = &mut test.client.sheet;
    (sheet.effects.0).extend([Source::Spell(HASTED), coated].map(laid));
    sheet.later.add(laid(Source::Spell(FRIGHTENED)), true);
    let tick = test.world.action_clock.ticks();
    super::struck::killed(&mut test.client, &mut test.world, tick);
    let left: Vec<_> = (test.client.sheet.effects.0.iter())
        .map(|effect| effect.source)
        .collect();
    assert_eq!(left, vec![Source::Spell(HASTED)]);
    assert!(test.client.sheet.later.is_empty());
}

/// Killed now, as by a deadly poison: with nothing else ended first.
fn dies(test: &mut TestClient) -> Vec<ServerMessage> {
    while test.end.receive().unwrap().is_some() {}
    let tick = test.world.action_clock.ticks();
    super::struck::killed(&mut test.client, &mut test.world, tick);
    std::iter::from_fn(|| test.end.receive().unwrap()).collect()
}

#[test]
fn nothing_slows_or_holds_them_once_dead() {
    use shared::bonus::{Effect, EndsOn, Source};
    use shared::spell::CHILLED;

    let (mut test, _) = beside(CreatureKind::Kobold);
    let tick = test.world.action_clock.ticks();
    test.client.update_speed(tick);
    let usual = test.client.speed;
    let effect = Effect {
        source: Source::Spell(CHILLED),
        bonuses: Vec::new(),
        start: 0,
        end: Some(tick + 1_000_000),
        ends_on: EndsOn::NOTHING,
    };
    test.client.sheet.effects.0.push(effect);
    test.client.update_speed(tick);
    let slow = test.client.speed;
    assert!(slow < usual, "{slow} of {usual}");
    test.client.energy.spend(tick, slow, slow * 200);
    dies(&mut test);
    assert_eq!(test.client.speed, usual);
    assert_eq!(test.client.energy.ready_at(tick, usual), tick);
}

#[test]
fn work_under_way_is_called_off_and_the_pack_sent_again() {
    use crate::combat::{Act, Pending};
    use shared::protocol::Landed;

    let (mut test, _) = beside(CreatureKind::Kobold);
    let me = test.client.entity_id();
    let tick = test.world.action_clock.ticks();
    test.client.fight.pending = Some(Pending {
        target: me,
        act: Act::Cook,
        lands_at: tick + 100,
    });
    let told = dies(&mut test);
    let cancelled = |message: &ServerMessage| {
        matches!(
            message,
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Cancelled,
                ..
            }
        )
    };
    assert!(told.iter().any(cancelled));
    assert!((told.iter()).any(|message| matches!(message, ServerMessage::Inventory(_))));
    assert!(test.client.fight.pending.is_none());
}

#[test]
fn steps_not_walked_are_answered_where_no_other_map_follows() {
    use crate::connections::Action;

    let mut test = TestClient::new();
    assert!(test.client.visit.is_none(), "on the world map");
    let at = test.client.world_position();
    for number in 1..=2 {
        let step = shared::movement::Step::new(1, 0).unwrap();
        test.client.waiting.push_back(Action::Step {
            number,
            count: number,
            step,
        });
    }
    dies(&mut test);
    test.client.send_position();
    let told: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    let answer = ServerMessage::Position {
        map: test.client_map(),
        step: 2,
        x: at.0,
        y: at.1,
    };
    assert!(told.contains(&answer), "{told:?}");
}
