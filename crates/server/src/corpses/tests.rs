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
