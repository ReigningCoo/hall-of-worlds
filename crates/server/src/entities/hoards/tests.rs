use std::collections::BTreeSet;

use shared::behaviour::Behaviours;
use shared::creature::CreatureKind;
use shared::ground::Load;
use shared::mob::{Floor, LAIR_NUMBER, Lair, Roster, dragon_spawn, hive_spawns};
use shared::poi::PoiKind;
use shared::protocol::ClientMessage;
use shared::rng::Seed;
use shared::site::Site;

use crate::connections::tests::TestClient;
use crate::entities::{Harmer, Mob, harm_mob};
use crate::storage::SiteId;

/// A cave with a dragon at its bottom: its seed and that level.
pub(in crate::entities) fn a_lair() -> (u64, u32) {
    let kind = PoiKind::RockCave;
    let found = (0..500).find_map(|n| {
        let site = Site::new(kind, Seed::new(n));
        let index = site.levels() - 1;
        let lair = Lair {
            site: kind,
            floor: Floor::of(&site, index),
            roster: Roster::EVERY,
        };
        (index >= 2).then_some(())?;
        let level = site.level(index);
        let stairs: Vec<_> = level.stairs.iter().map(|s| (s.x, s.y)).collect();
        dragon_spawn(Seed::new(n), lair, &level.level, &stairs)?;
        // Not one given over to a hive.
        let (behaviours, levels) = (Behaviours::built_in(), (index, site.levels()));
        let hive = hive_spawns(
            Seed::new(n),
            levels,
            kind,
            &level.level,
            &stairs,
            &behaviours,
        );
        hive.is_empty().then_some((n, index))
    });
    found.expect("a dragon in one of so many caves")
}

/// A player on the level of a dragon's lair, by the stairs.
pub(in crate::entities) fn in_a_lair() -> TestClient {
    let (seed, level) = a_lair();
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::RockCave,
        seed,
        level,
        ruin: 0,
    }]);
    test
}

pub(in crate::entities) fn dragon(test: &mut TestClient) -> &mut Mob {
    let mobs = &mut test.world.populations.0.values_mut().next().unwrap().mobs;
    let dragon = mobs.iter_mut().find(|mob| mob.number == LAIR_NUMBER);
    dragon.expect("the dragon")
}

fn place(test: &TestClient) -> (SiteId, u32) {
    test.client.visit.as_ref().unwrap().population()
}

/// How many heaps of coins lie on the level.
fn heaps(test: &TestClient) -> usize {
    let (site, index) = place(test);
    let ground = &test.world.sites[&site].levels[&index].ground;
    let loads = ground.values().map(|items| Load::of(items));
    loads.filter(|load| *load == Load::Coins).count()
}

#[test]
fn a_lairs_dragon_sleeps_alone_on_its_hoard() {
    let mut test = in_a_lair();
    let mobs = &test.world.populations.0[&place(&test)].mobs;
    assert_eq!(mobs.len(), 1);
    let one = dragon(&mut test);
    assert_eq!(one.kind, CreatureKind::Dragon);
    assert!(one.asleep());
    assert_eq!(one.stage(0), shared::livestock::Stage::Adult);
    assert_eq!(heaps(&test), 6);
}

#[test]
fn a_hoard_is_laid_once() {
    let mut test = in_a_lair();
    let (site, index) = place(&test);
    let level = test.world.site_mut(site).levels.get_mut(&index).unwrap();
    assert_eq!(level.hoards, BTreeSet::from([LAIR_NUMBER]));
    level.ground.clear();
    // Everyone gone and back: it isn't laid again.
    test.world.populations.0.clear();
    let (seed, level) = a_lair();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::RockCave,
        seed,
        level,
        ruin: 0,
    }]);
    assert!(dragon(&mut test).asleep());
    assert_eq!(heaps(&test), 0);
}

#[test]
fn a_dead_dragon_carried_none_of_it() {
    let mut test = in_a_lair();
    let (at, id) = (place(&test), dragon(&mut test).id);
    let tick = test.world.action_clock.ticks();
    let by = Harmer {
        id: test.client.entity_id(),
        position: (0, 0),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Magic,
    };
    let harm = shared::vitals::Points::whole(1_000_000);
    let hit = harm_mob(&mut test.world, (at, at.1), id, harm, by, tick).unwrap();
    assert_eq!(hit.left, 0);
    assert_eq!(heaps(&test), 6);
}
