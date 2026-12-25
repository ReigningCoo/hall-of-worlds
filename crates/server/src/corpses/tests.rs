use shared::butchery::{Condition, Corpse, Piece, Taking};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::id::Id;
use shared::item::ItemKind;
use shared::livestock::{Carcass, Stage};
use shared::protocol::{ButcherAsk, ButcherNews, ClientMessage, CorpseLook, ServerMessage};

use super::*;
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

/// A player in a castle with a cow's corpse under them, dead since `died`.
fn by_a_cow(died: u64) -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let visit = test.client.visit.as_ref().expect("in the castle");
    let (site, index, at) = (visit.id(), visit.index(), visit.spot());
    let id = Id::for_test(77);
    let animal = Carcass::of_kind(CreatureKind::Cattle).expect("cattle");
    let corpse = Corpse::new(&animal, id, 500_000, Condition::default());
    let look = CorpseLook {
        id,
        kind: CreatureKind::Cattle,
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
    let level = test.world.site_mut(site).levels.entry(index).or_default();
    level.corpses.insert(
        id,
        CorpseSave {
            corpse,
            look,
            died,
            snared_until: None,
        },
    );
    (test, id)
}

fn now() -> u64 {
    crate::quests::unix_now().max(0) as u64
}

/// The corpses the player is told of after a sync.
fn told(test: &mut TestClient) -> Option<Vec<Id>> {
    sync(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[])
        .into_iter()
        .find_map(|message| match message {
            ServerMessage::Butcher(ButcherNews::Corpses(looks)) => {
                Some(looks.iter().map(|look| look.id).collect())
            }
            _ => None,
        })
}

fn butcher(test: &mut TestClient, ask: ButcherAsk) -> Vec<ButcherNews> {
    let answers = test.send(&[ClientMessage::Butcher(ask)]);
    let news = answers.into_iter().filter_map(|message| match message {
        ServerMessage::Butcher(news) => Some(news),
        _ => None,
    });
    news.collect()
}

#[test]
fn players_are_told_of_corpses_until_they_have_lain_an_hour() {
    let (mut test, cow) = by_a_cow(now());
    assert_eq!(told(&mut test), Some(vec![cow]));
    assert_eq!(told(&mut test), None, "only told again on a change");
    let (mut test, _) = by_a_cow(now() - shared::butchery::CORPSE_LASTS_SECONDS);
    assert_eq!(told(&mut test), Some(vec![]));
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index) = (visit.id(), visit.index());
    assert!(test.world.site(site).levels[&index].corpses.is_empty());
}

#[test]
fn parts_are_offered_by_skill_and_taking_one_trains_butchery() {
    let (mut test, cow) = by_a_cow(now());
    let news = butcher(&mut test, ButcherAsk::Look { corpse: cow });
    let Some(ButcherNews::Parts { parts, .. }) = news.first() else {
        panic!("the parts: {news:?}");
    };
    let meat = parts.iter().find(|part| part.piece == Piece::Meat).unwrap();
    assert!(matches!(meat.taking, Taking::At(_)));
    let liver = parts
        .iter()
        .find(|p| p.piece == Piece::Organ("liver".into()));
    assert_eq!(liver.map(|liver| liver.taking), Some(Taking::Beyond));
    let count = parts.len();

    // Beyond them: refused at once.
    let slot = liver.unwrap().slot;
    let news = butcher(&mut test, ButcherAsk::Take { corpse: cow, slot });
    assert!(
        matches!(news[..], [ButcherNews::Refused { .. }]),
        "{news:?}"
    );

    let slot = meat.slot;
    let news = butcher(&mut test, ButcherAsk::Take { corpse: cow, slot });
    assert!(matches!(news[0], ButcherNews::Started { .. }), "{news:?}");
    assert!(matches!(news[1], ButcherNews::Taken { .. }), "{news:?}");
    let Some(ButcherNews::Parts { parts, .. }) = news.get(2) else {
        panic!("what is left: {news:?}");
    };
    assert_eq!(parts.len(), count - 1);
    let carried = test.client.inventory.items.iter();
    assert!(
        carried
            .into_iter()
            .any(|placed| placed.item.kind == ItemKind::Meat)
            || told_ground_has_meat(&test)
    );
    let butchery = shared::skill::SkillId::find(shared::butchery::BUTCHERY).unwrap();
    assert!(test.client.sheet.skills.total(butchery) > 0, "practised");

    // Gone for everyone: taking it again is refused.
    let news = butcher(&mut test, ButcherAsk::Take { corpse: cow, slot });
    assert!(
        matches!(news[..], [ButcherNews::Refused { .. }]),
        "{news:?}"
    );
}

/// A cut too heavy to carry lies under the player.
fn told_ground_has_meat(test: &TestClient) -> bool {
    let visit = test.client.visit.as_ref().unwrap();
    let level = test
        .world
        .sites
        .get(&visit.id())
        .and_then(|s| s.levels.get(&visit.index()));
    level.is_some_and(|level| {
        (level.ground.values().flatten()).any(|item| item.kind == ItemKind::Meat)
    })
}

#[test]
fn bodies_go_by_what_is_left_in_them() {
    let id = Id::for_test(5);
    let look = CorpseLook {
        id,
        kind: CreatureKind::Goblin,
        gender: Gender::Male,
        appearance: Default::default(),
        stage: Stage::Adult,
        heading: Default::default(),
        at: shared::spot::Spot::new(0, 0),
        loot: false,
        parts: false,
        alive: false,
        void: false,
    };
    let died = 1_000;
    let body = CorpseSave {
        corpse: Corpse::bare(id),
        look,
        died,
        snared_until: None,
    };
    let lasts = shared::butchery::BODY_LASTS_SECONDS;
    // Nothing to butcher: gone once emptied, or a bag after a minute.
    assert!(body.gone(died, false));
    assert!(!body.gone(died + lasts - 1, true));
    assert!(body.gone(died + lasts, true));
    // An animal's that never had parts lies its minute, empty or not.
    let mut eagle = body.clone();
    eagle.look.kind = CreatureKind::Eagle;
    for loot in [false, true] {
        assert!(!eagle.gone(died + lasts - 1, loot));
        assert!(eagle.gone(died + lasts, loot));
    }
    // Parts left: its hour, whatever it holds.
    let animal = Carcass::of_kind(CreatureKind::Cattle).expect("cattle");
    let cow = CorpseSave {
        corpse: Corpse::new(&animal, id, 500_000, Condition::default()),
        ..body
    };
    assert!(!cow.gone(died + lasts, false));
    assert!(!cow.gone(died + lasts, true));
    assert!(cow.gone(died + shared::butchery::CORPSE_LASTS_SECONDS, true));
}

#[test]
fn an_animal_with_nothing_to_butcher_still_leaves_a_body() {
    let (mut test, _) = by_a_cow(now());
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index, at) = (visit.id(), visit.index(), visit.spot());
    for (id, kind, left) in [
        (91, CreatureKind::Eagle, true),
        (92, CreatureKind::Hawk, true),
        (93, CreatureKind::Goblin, false),
    ] {
        let id = Id::for_test(id);
        let shown = leave::Shown {
            kind,
            gender: Gender::Female,
            appearance: Default::default(),
            stage: Stage::Adult,
            heading: Default::default(),
            void: false,
        };
        lie(
            (&mut test.world, site, index),
            (id, at),
            shown,
            None,
            Vec::new(),
        );
        let bodies = &test.world.site(site).levels[&index].corpses;
        assert_eq!(bodies.contains_key(&id), left, "{kind:?}");
    }
}

#[test]
fn a_body_holds_its_loot_hidden_until_it_goes() {
    let (mut test, cow) = by_a_cow(now());
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index, at) = (visit.id(), visit.index(), visit.spot());
    let level = test.world.site_mut(site).levels.get_mut(&index).unwrap();
    let knife = shared::item::Item::new(Id::for_test(9), shared::item::ItemKind::Dagger);
    crate::ground::lay_at(&mut level.ground, at, [knife]);
    sync(std::slice::from_mut(&mut test.client), &mut test.world);
    let told = test.send(&[]);
    let looks = told.iter().find_map(|message| match message {
        ServerMessage::Butcher(ButcherNews::Corpses(looks)) => Some(looks.clone()),
        _ => None,
    });
    let looks = looks.expect("told of the body");
    assert_eq!(looks.len(), 1);
    assert!(looks[0].loot && looks[0].parts && looks[0].id == cow);
    // Its things are reached as a bag's, but not shown as one.
    crate::ground::sync(std::slice::from_mut(&mut test.client), &mut test.world);
    let mut told = told;
    told.extend(test.send(&[]));
    assert!(
        told.iter()
            .any(|m| matches!(m, ServerMessage::GroundItems { items, .. } if !items.is_empty()))
    );
    assert!(
        !told
            .iter()
            .any(|m| matches!(m, ServerMessage::GroundSeen { at: seen, .. } if *seen == at))
    );
}

#[test]
fn bodies_in_ones_own_room_at_the_inn_are_told_and_go() {
    use shared::inn::spots;
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.send(&[ClientMessage::Up]);
    let visit = test.client.visit.as_ref().expect("upstairs");
    let room = visit
        .own_rooms()
        .into_iter()
        .next()
        .expect("their own copy");
    let (index, at) = (visit.index(), visit.spot());
    let id = Id::for_test(78);
    let animal = Carcass::of_kind(CreatureKind::Cattle).expect("cattle");
    let body = |died| CorpseSave {
        corpse: Corpse::new(&animal, id, 500_000, Condition::default()),
        look: CorpseLook {
            id,
            kind: CreatureKind::Cattle,
            gender: Gender::Female,
            appearance: Default::default(),
            stage: Stage::Adult,
            heading: Default::default(),
            at,
            loot: false,
            parts: false,
            alive: false,
            void: false,
        },
        died,
        snared_until: None,
    };
    let level = test.world.site_mut(room).levels.entry(index).or_default();
    level.corpses.insert(id, body(now()));
    assert_eq!(told(&mut test), Some(vec![id]));
    let old = body(now() - shared::butchery::CORPSE_LASTS_SECONDS);
    let level = test.world.site_mut(room).levels.entry(index).or_default();
    level.corpses.insert(id, old);
    assert_eq!(told(&mut test), Some(vec![]));
    assert!(test.world.site(room).levels[&index].corpses.is_empty());
}

#[test]
fn a_body_past_the_planets_seam_lies_where_it_is_walked_to() {
    use shared::spot::Spot;
    let mut test = TestClient::new();
    let width = test.world.wilderness.wild.width();
    let shown = || Shown {
        kind: CreatureKind::Cattle,
        gender: Gender::Female,
        appearance: Default::default(),
        stage: Stage::Adult,
        heading: Default::default(),
        void: true,
    };
    for (n, x) in [(1, width + 3), (2, 3 - width), (3, 3)] {
        let (id, at) = (Id::for_test(n), Spot::middle_of((x, 5)));
        let level = (&mut test.world, SiteId::Wilderness, 0);
        lie(level, (id, at), shown(), None, Vec::new());
        let bodies = &test.world.site(SiteId::Wilderness).levels[&0].corpses;
        assert_eq!(bodies[&id].look.at, Spot::middle_of((3, 5)));
    }
}

/// The meat a player takes off a snare's catch that dies (or died) `died`,
/// its snare going at `until`, and what is told of the catch before.
fn from_a_snare(died: u64, until: u64) -> (Option<CorpseLook>, Option<shared::item::Item>) {
    let (mut test, cow) = by_a_cow(died);
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index) = (visit.id(), visit.index());
    let level = test.world.site_mut(site).levels.get_mut(&index).unwrap();
    level.corpses.get_mut(&cow).unwrap().snared_until = Some(until);
    sync(std::slice::from_mut(&mut test.client), &mut test.world);
    let look = test
        .send(&[])
        .into_iter()
        .find_map(|message| match message {
            ServerMessage::Butcher(ButcherNews::Corpses(looks)) => looks.into_iter().next(),
            _ => None,
        });
    let level = &test.world.site(site).levels[&index];
    let slot = level.corpses.get(&cow).and_then(|body| {
        let parts = &body.corpse.parts;
        parts.iter().find(|part| part.piece == Piece::Meat)
    });
    let Some(slot) = slot.map(|part| part.slot) else {
        return (look, None);
    };
    butcher(&mut test, ButcherAsk::Take { corpse: cow, slot });
    let level = &test.world.site(site).levels[&index];
    assert!(!level.corpses[&cow].is_alive(now()), "butchering kills it");
    let carried = test
        .client
        .inventory
        .items
        .iter()
        .map(|placed| &placed.item);
    let meat = carried
        .chain(level.ground.values().flatten())
        .find(|item| item.kind == ItemKind::Meat);
    (look, meat.cloned())
}

#[test]
fn a_snares_catch_lives_then_spoils_and_goes_with_its_snare() {
    use shared::durability::FULL;
    use shared::trap::{CATCH_LIVES_SECONDS, OWN_TRAP_SECONDS};
    let day = CATCH_LIVES_SECONDS;
    assert_eq!(OWN_TRAP_SECONDS, 2 * day);
    // Alive: its meat is as fresh as can be.
    let (look, meat) = from_a_snare(now() + day / 2, now() + day);
    assert!(look.unwrap().alive);
    assert_eq!(meat.unwrap().condition.now, FULL);
    // Dead some hours, far past the hour other bodies lie: spoiled so far.
    let (look, meat) = from_a_snare(now() - day / 4, now() + day / 2);
    assert!(!look.unwrap().alive);
    let little = meat.unwrap().condition.now;
    assert!(little < FULL, "{little}");
    // Dead longer: spoiled further.
    let (_, meat) = from_a_snare(now() - day / 2, now() + day / 4);
    assert!(meat.unwrap().condition.now < little);
    // Its snare gone, so is it, alive or not.
    for died in [now() - day, now() + day / 2] {
        let (look, meat) = from_a_snare(died, now());
        assert!(look.is_none() && meat.is_none());
    }
}
