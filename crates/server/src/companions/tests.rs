//! Companions kept by the server: given, brought beside their owner, held
//! off the levels on the world map and brought into the next site as they
//! were, taken away when their owner leaves, knocked out across a save, and
//! the client's asks.

use shared::companion::{CompanionAsk, CompanionKind, CompanionNews, CompanionRefusal, Stance};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::rng::Seed;
use shared::vitals::Points;

use super::{Companions, Rolled, ask, give, keep};
use crate::connections::tests::TestClient;
use crate::entities::{Harmer, Mob, harm_mob};

/// A player in a castle with a wolf of theirs, given and brought beside
/// them.
pub(super) fn with_wolf() -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled {
        creature: CreatureKind::Wolf,
        seed: Seed::new(7),
    };
    let given = (rolled, CompanionKind::Pet, "Rex".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    kept(&mut test);
    (test, id)
}

/// A tick of keeping companions.
pub(super) fn kept(test: &mut TestClient) {
    keep(std::slice::from_mut(&mut test.client), &mut test.world);
}

pub(super) fn mob(test: &TestClient, id: Id) -> Option<Mob> {
    let mut mobs = test.world.populations.0.values().flat_map(|p| &p.mobs);
    mobs.find(|mob| mob.id == id).cloned()
}

pub(super) fn told(answers: &[ServerMessage]) -> Vec<CompanionNews> {
    (answers.iter())
        .filter_map(|answer| match answer {
            ServerMessage::Companion(news) => Some(news.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_companion_given_arrives_beside_its_owner_and_is_told_of() {
    let (mut test, id) = with_wolf();
    let here = test.client.visit.as_ref().unwrap();
    let (place, me) = (here.population(), here.spot().cell());
    let (at, spot) = test.world.escortee_at(id).expect("on the level");
    assert_eq!(at, place);
    let (dx, dy) = (spot.cell().0 - me.0, spot.cell().1 - me.1);
    assert!(dx.abs().max(dy.abs()) <= 1);
    let news = told(&test.send(&[]));
    assert!(
        matches!(&news[..], [CompanionNews::All(all)] if all.len() == 1 && all[0].companion.id == id)
    );
}

#[test]
fn it_is_held_on_the_world_map_and_comes_into_the_next_site_as_it_was() {
    let (mut test, id) = with_wolf();
    let tick = test.world.action_clock.ticks();
    let (place, _) = test.world.escortee_at(id).unwrap();
    let by = Harmer {
        id: Id::for_test(99),
        position: (0, 0),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Blow,
    };
    harm_mob(
        &mut test.world,
        (place, place.1),
        id,
        Points::whole(3),
        by,
        tick,
    )
    .unwrap();
    let health = mob(&test, id).unwrap().health(tick);
    assert!(crate::sites::put_out(&mut test.client, &mut test.world));
    kept(&mut test);
    assert!(test.world.escortee_at(id).is_none());
    test.send(&[ClientMessage::DevEnterSite {
        kind: shared::poi::PoiKind::RockCave,
        seed: 1,
        level: 0,
        ruin: 0,
    }]);
    kept(&mut test);
    let (at, _) = test.world.escortee_at(id).expect("brought along");
    assert_eq!(Some(at), test.client.visit.as_ref().map(|v| v.population()));
    assert_eq!(mob(&test, id).unwrap().health(tick), health);
}

#[test]
fn it_goes_when_its_owner_leaves_the_world() {
    let (mut test, id) = with_wolf();
    keep(&mut [], &mut test.world);
    assert!(test.world.escortee_at(id).is_none());
    // Back, it is made again beside them.
    kept(&mut test);
    assert!(test.world.escortee_at(id).is_some());
}

#[test]
fn knocked_out_it_is_saved_so_and_made_again_lying_down() {
    let (mut test, id) = with_wolf();
    test.client.unsaved = false;
    let tick = test.world.action_clock.ticks();
    assert!(test.world.knock_out_companion(id, tick));
    kept(&mut test);
    let saved = test.client.companions.to_save();
    assert!(saved[0].out && test.client.unsaved);
    let text = ron::to_string(&saved).unwrap();
    let loaded: Vec<crate::storage::CompanionSave> = ron::from_str(&text).unwrap();
    assert_eq!(loaded, saved);
    // Logged out and in again.
    keep(&mut [], &mut test.world);
    test.client.companions = Companions::loaded(loaded);
    kept(&mut test);
    assert!(mob(&test, id).expect("made again").knocked_out());
}

#[test]
fn asks_change_only_the_players_own_companions() {
    let (mut test, id) = with_wolf();
    test.send(&[]);
    let world = &mut test.world;
    let stance = CompanionAsk::Stance {
        who: id,
        stance: Stance::Stay,
    };
    assert!(ask(&mut test.client, world, stance, 6));
    let bad = CompanionAsk::Rename {
        who: id,
        name: "  ".into(),
    };
    assert!(ask(&mut test.client, world, bad, 6));
    let script = CompanionAsk::Script {
        who: id,
        script: None,
    };
    assert!(ask(&mut test.client, world, script, 6));
    let other = CompanionAsk::Stance {
        who: Id::for_test(5),
        stance: Stance::Free,
    };
    assert!(ask(&mut test.client, world, other, 6));
    let news = told(&test.send(&[]));
    assert!(
        matches!(&news[0], CompanionNews::Changed(one) if one.companion.stance == Stance::Stay)
    );
    assert_eq!(news[1], CompanionNews::Refused(CompanionRefusal::BadName));
    assert_eq!(
        news[2],
        CompanionNews::Refused(CompanionRefusal::NotHireling)
    );
    assert_eq!(news[3], CompanionNews::Refused(CompanionRefusal::NotYours));
    // The mob takes it up, keeping to where it stood.
    kept(&mut test);
    let tie = mob(&test, id).unwrap().companion().cloned().unwrap();
    assert_eq!(tie.stance, Stance::Stay);
    assert!(tie.stay.is_some());
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Dismiss(id),
        6
    ));
    assert!(test.client.companions.kept.is_empty());
    assert!(test.world.escortee_at(id).is_none());
}
