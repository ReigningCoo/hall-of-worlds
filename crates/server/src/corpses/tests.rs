use shared::butchery::{Condition, Corpse, Piece, Taking};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::id::Id;
use shared::item::ItemKind;
use shared::livestock::{Carcass, Stage};
use shared::protocol::{ButcherAsk, ButcherNews, ClientMessage, CorpseLook, ServerMessage};

use super::*;
use crate::connections::tests::TestClient;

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
        void: false,
    };
    let level = test.world.site_mut(site).levels.entry(index).or_default();
    level.corpses.insert(id, CorpseSave { corpse, look, died });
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
        void: false,
    };
    let died = 1_000;
    let body = CorpseSave {
        corpse: Corpse::bare(id),
        look,
        died,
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
