use std::collections::BTreeSet;

use shared::dark_gate::{
    ARRIVE_FROM_GATE, GUARD_RETURNS_TICKS, PLAYER_QUARTERS, PlanetGates, RECOVERY_TICKS,
};
use shared::hall::GateAddress;
use shared::protocol::{ClientMessage, DevGates};
use shared::world::WorldSeed;

use super::super::wild::keep_wild_areas;
use super::super::{Doing, Mob, cells_apart, gear};
use super::near::gate_cell;
use crate::ServerWorld;
use crate::connections::tests::TestClient;
use crate::dark_gates::GateStore;
use crate::storage::SiteId;
use crate::storage::Storage;
use crate::storage::tests::TestFolder;

/// The seed whose World Gates these are about.
const SEED: u64 = 1;

/// Which of the planet's gates is dark, and its address.
pub(super) fn dark_gate(world: &ServerWorld) -> (u8, GateAddress) {
    let first = GateAddress::for_world(world.seed, 0).unwrap();
    match world.dark_gates.on_planet(first.seed()) {
        PlanetGates::Dark(dark) => (dark, GateAddress::for_world(world.seed, dark).unwrap()),
        gates => panic!("{gates:?}"),
    }
}

fn tick(test: &mut TestClient) {
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
}

/// Goes into the wilderness from the world map at the dark gate.
fn explore(test: &mut TestClient) {
    test.client.character.hall = None;
    let (dark, _) = dark_gate(&test.world);
    test.client.character.world_position = test.world.gate_position(dark).unwrap();
    test.send(&[ClientMessage::Down]);
    tick(test);
}

fn leave(test: &mut TestClient) {
    test.send(&[ClientMessage::Up]);
    tick(test);
    assert!(test.client.visit.is_none(), "left");
}

fn by_the_gate(world: ServerWorld) -> TestClient {
    let mut test = TestClient::of(world);
    explore(&mut test);
    test
}

fn guards(test: &TestClient) -> Vec<&Mob> {
    let place = test.client.visit.as_ref().unwrap().population();
    let mobs = &test.world.populations.0[&place].mobs;
    mobs.iter().filter(|mob| mob.is_guard()).collect()
}

fn ids(test: &TestClient) -> BTreeSet<shared::id::Id> {
    guards(test).iter().map(|mob| mob.id).collect()
}

fn planet(test: &TestClient) -> u32 {
    dark_gate(&test.world).1.seed()
}

/// The gate's cell in the player's frame.
fn gate_near(test: &TestClient, entrance: u8) -> (i64, i64) {
    let x = test.client.visit.as_ref().unwrap().position().0;
    gate_cell(&test.world, entrance, x).unwrap()
}

/// Puts the player out of sight of the gate, or beside it.
fn stand(test: &mut TestClient, at: (i64, i64)) {
    let visit = test.client.visit.as_mut().unwrap();
    visit.move_for_test(at);
}

fn kill(test: &mut TestClient, id: shared::id::Id) {
    let place = test.client.visit.as_ref().unwrap().population();
    gear::bury(&mut test.world, place, 0, id, true);
}

#[test]
fn a_dark_gate_has_its_guards_and_players_arrive_out_of_their_sight() {
    let test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let (dark, _) = dark_gate(&test.world);
    let gate = gate_near(&test, dark);
    let wanted = test.world.dark_gates.guards(planet(&test)).unwrap();
    let all = guards(&test);
    assert_eq!(all.len() as u32, wanted.guards.count(PLAYER_QUARTERS));
    for mob in &all {
        assert!(mob.void && mob.kind == wanted.guards.kind);
        assert!(cells_apart(mob.position, gate) <= shared::dark_gate::FURTHEST_POST + 3);
    }
    assert_eq!(all.iter().filter(|mob| mob.boss.is_some()).count(), 1);
    let at = test.client.visit.as_ref().unwrap().position();
    assert_eq!(cells_apart(at, gate), ARRIVE_FROM_GATE);
}

#[test]
fn walking_away_and_back_or_a_second_player_brings_no_second_set() {
    let mut test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let first = ids(&test);
    leave(&mut test);
    explore(&mut test);
    assert_eq!(ids(&test), first);
    for _ in 0..5 {
        tick(&mut test);
    }
    assert_eq!(ids(&test), first);
}

#[test]
fn the_fallen_stay_down_after_a_restart_and_come_back_unseen_in_time() {
    let folder = TestFolder::new();
    let seed = WorldSeed::new(SEED);
    let open = || {
        let storage = Storage::in_folder(&folder.0, seed.id());
        let mut world = ServerWorld::open(seed, storage.clone()).unwrap();
        world.dark_gates = GateStore::load(&storage, world.action_clock.clone()).unwrap();
        world
    };
    let mut test = by_the_gate(open());
    let count = guards(&test).len();
    let boss = guards(&test)
        .iter()
        .find(|mob| mob.boss.is_some())
        .unwrap()
        .id;
    kill(&mut test, boss);
    tick(&mut test);
    assert_eq!(guards(&test).len(), count - 1);
    drop(test.leave());
    // Started again: made anew, but for the one that fell.
    let mut test = by_the_gate(open());
    assert_eq!(guards(&test).len(), count - 1);
    assert!(guards(&test).iter().all(|mob| mob.boss.is_none()));
    // In time it comes back, but never in view of the player.
    let (dark, _) = dark_gate(&test.world);
    let gate = gate_near(&test, dark);
    test.world.dark_gates.skip(GUARD_RETURNS_TICKS as u32);
    stand(&mut test, (gate.0, gate.1 + 1));
    tick(&mut test);
    assert_eq!(guards(&test).len(), count - 1, "in plain view");
    stand(&mut test, (gate.0, gate.1 + 90));
    tick(&mut test);
    assert_eq!(guards(&test).len(), count);
    let back = guards(&test).into_iter().find(|mob| mob.boss.is_some());
    let back = back.unwrap();
    assert!(cells_apart(back.position, gate) <= 3, "out of the gate");
    assert!(matches!(back.doing, Doing::GoingHome { .. }));
}

#[test]
fn restored_they_walk_into_the_gate_before_whoever_sees_and_no_more_come() {
    let mut test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let (dark, _) = dark_gate(&test.world);
    let gate = gate_near(&test, dark);
    stand(&mut test, (gate.0, gate.1 + 1));
    test.send(&[ClientMessage::DevGates(DevGates::Relight)]);
    tick(&mut test);
    let count = guards(&test).len();
    assert!(
        guards(&test).iter().all(|mob| !mob.is_leaving()),
        "recovering"
    );
    leave(&mut test);
    test.send(&[ClientMessage::Down]);
    tick(&mut test);
    let at = test.client.visit.as_ref().unwrap().position();
    assert_eq!(cells_apart(at, gate), ARRIVE_FROM_GATE, "still guarded");
    stand(&mut test, (gate.0, gate.1 + 1));
    test.world.dark_gates.skip(RECOVERY_TICKS as u32);
    tick(&mut test);
    let left = guards(&test);
    assert_eq!(left.len(), count, "none blinks out in sight");
    assert!(left.iter().all(|mob| mob.is_leaving() && mob.peaceful()));
    // Beside the gate, one goes into it and is gone a moment later.
    let place: (SiteId, u32) = test.client.visit.as_ref().unwrap().population();
    let mobs = &mut test.world.populations.0.get_mut(&place).unwrap().mobs;
    let one = mobs.iter_mut().find(|mob| mob.is_guard()).unwrap();
    let id = one.id;
    one.put((gate.0 + 1, gate.1));
    tick(&mut test);
    let inside = guards(&test).into_iter().find(|mob| mob.id == id);
    assert_eq!(inside.expect("still seen").position, gate);
    test.world.action_clock.advance(20);
    tick(&mut test);
    assert!(!ids(&test).contains(&id));
    // Unseen, the rest are gone at once, and nobody takes their place.
    stand(&mut test, (gate.0, gate.1 + 90));
    tick(&mut test);
    tick(&mut test);
    assert!(guards(&test).is_empty());
}

#[test]
fn whoever_comes_back_finds_them_calm_at_their_posts() {
    let mut test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let posts: Vec<_> = guards(&test).iter().map(|mob| mob.position).collect();
    let me = test.client.entity_id();
    let place = test.client.visit.as_ref().unwrap().population();
    let mobs = &mut test.world.populations.0.get_mut(&place).unwrap().mobs;
    super::rouse(mobs);
    for mob in mobs.iter_mut().filter(|mob| mob.is_guard()) {
        // After the player, whom they then killed.
        mob.put((mob.position.0, mob.position.1 + 9));
        mob.target = Some(me);
        mob.doing = Doing::Going {
            after: me,
            last_seen: mob.position,
            gap: 1,
        };
    }
    leave(&mut test);
    explore(&mut test);
    let back = guards(&test);
    assert_eq!(
        back.iter().map(|mob| mob.position).collect::<Vec<_>>(),
        posts
    );
    for mob in back {
        assert!(mob.doing == Doing::Idle && mob.target.is_none());
        assert!(mob.wariness.is_unaware() && !mob.guard.as_ref().unwrap().roused);
    }
}

#[test]
fn nobody_past_dark_gates_meets_guards() {
    let mut test = TestClient::of(ServerWorld::new(WorldSeed::new(SEED)));
    test.send(&[ClientMessage::DevGates(DevGates::Won(true))]);
    explore(&mut test);
    assert!(guards(&test).is_empty());
}

#[test]
fn someone_past_dark_gates_never_arrives_among_guards_there_for_another() {
    let mut test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let (dark, _) = dark_gate(&test.world);
    let off_gate = |test: &TestClient| {
        let at = test.client.visit.as_ref().unwrap().position();
        cells_apart(at, gate_cell(&test.world, dark, at.0).unwrap())
    };
    let held_back = off_gate(&test);
    // As another player would find it, had they stayed.
    test.client.endgame.saved.won = true;
    test.client.visit = None;
    test.client.character.world_position = test.world.gate_position(dark).unwrap();
    test.send(&[ClientMessage::Down]);
    assert_eq!(off_gate(&test), held_back);
    // The guards gone, straight to the gate's own ground.
    leave(&mut test);
    test.world.populations.0.clear();
    explore(&mut test);
    assert!(off_gate(&test) < held_back);
}

#[test]
fn one_killed_leaves_only_a_body_and_no_record_of_it() {
    let mut test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let id = guards(&test)[0].id;
    kill(&mut test, id);
    let levels = &test.world.site(SiteId::Wilderness).levels;
    let level = levels.values().next().expect("where it lies");
    assert!(level.dead.is_empty() && level.mobs.is_empty());
    let look = &level.corpses.values().next().expect("its body").look;
    assert!(look.void && !look.loot && !look.parts);
    let down = test.world.dark_gates.guards(planet(&test)).unwrap().down;
    assert_eq!(down.len(), 1);
    assert!(test.world.kills.last().is_some_and(|kill| kill.guard));
}

#[test]
fn they_are_against_every_player_and_no_creature_of_the_land() {
    use shared::creature::{CreatureKind, Temper};
    use shared::sheet::Feeling;
    let mut test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let post = guards(&test)[0].position;
    let place = test.client.visit.as_ref().unwrap().population();
    let mobs = &mut test.world.populations.0.get_mut(&place).unwrap().mobs;
    let guard = mobs.iter_mut().find(|mob| mob.is_guard()).unwrap();
    for kind in [guard.kind, CreatureKind::Human, CreatureKind::Orc] {
        assert_eq!(guard.feeling(kind, None), Feeling::Unfriendly);
    }
    assert_eq!(guard.temper(), Temper::Hostile);
    let leash = shared::dark_gate::GUARD_LEASH;
    assert!(!guard.deserts((post.0 + leash - 3, post.1)));
    assert!(guard.deserts((post.0 + leash + 4, post.1)));
    super::rouse(std::slice::from_mut(guard));
    assert!(
        !guard.deserts((post.0 + leash + 4, post.1)),
        "after an archer"
    );
    guard.guard.as_mut().unwrap().leaving = true;
    assert_eq!(guard.feeling(CreatureKind::Human, None), Feeling::Neutral);
}

#[test]
fn a_companion_told_to_fight_is_against_them_whatever_their_kind() {
    use super::super::choice::others_of;
    let test = by_the_gate(ServerWorld::new(WorldSeed::new(SEED)));
    let behaviours = test.world.populations.1.clone();
    let place = test.client.visit.as_ref().unwrap().population();
    let mobs = &test.world.populations.0[&place].mobs;
    let others = others_of(mobs);
    let mut land = mobs.iter().find(|mob| mob.is_guard()).unwrap().clone();
    let guards: Vec<_> = guards(&test).iter().map(|mob| mob.id).collect();
    // One of the land, of their own kind: they leave each other be.
    land.guard = None;
    land.id = crate::ids::new_id();
    land.find_foes(&others, &behaviours);
    assert!(guards.iter().all(|id| !land.foes.contains(id)));
    // The same one, someone's pet let fight as it likes.
    land.companion = Some(super::super::companion::Tie::new(
        test.client.entity_id(),
        shared::companion::CompanionKind::Pet,
        "Rex".into(),
        shared::companion::Stance::Free,
    ));
    land.find_foes(&others, &behaviours);
    assert!(guards.iter().all(|id| land.foes.contains(id)));
}
