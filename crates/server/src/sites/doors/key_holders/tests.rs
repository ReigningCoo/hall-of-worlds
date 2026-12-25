use shared::mob::{Floor, HIVE_NUMBERS, Lair, hive_spawns, site_spawns};
use shared::poi::{ChunkPos, Poi, PoiKind};
use shared::rng::Seed;
use shared::site::Site;
use shared::world::WorldSeed;

use super::key_holders;
use crate::ServerWorld;

#[test]
fn a_hive_levels_keys_go_only_to_its_members_and_other_levels_to_their_mobs() {
    let world = ServerWorld::new(WorldSeed::new(1));
    let mut hives = 0;
    for n in 0..400 {
        let seed = Seed::new(n);
        let site = Site::new(PoiKind::RockCave, seed);
        let levels = site.levels();
        if levels < 2 {
            continue;
        }
        let poi = Poi {
            kind: PoiKind::RockCave,
            chunk: ChunkPos { x: 0, y: 0 },
            x: 0,
            y: 0,
            seed,
            desert: false,
            roster: shared::mob::Roster::EVERY,
        };
        for index in 0..levels {
            let level = site.level(index);
            let stairs: Vec<_> = level.stairs.iter().map(|s| (s.x, s.y)).collect();
            let behaviours = &world.populations.1;
            let at = (index, levels);
            let floor = shared::mob::Floor::of(&site, index);
            let hive = hive_spawns(seed, at, poi.kind, &level.level, &stairs, behaviours);
            let holders = key_holders(&world, &poi, floor, &level, &stairs);
            if hive.is_empty() {
                assert!(holders.iter().all(|mob| mob.number < HIVE_NUMBERS));
            } else {
                hives += 1;
                assert_eq!(holders, hive);
            }
        }
        if hives >= 2 {
            return;
        }
    }
    panic!("found {hives} hives");
}

/// A farm's and a camp's keys go only to who is really there, none of them
/// shut in a pen.
#[test]
fn farms_and_camps_keys_go_to_those_who_live_there() {
    let world = ServerWorld::new(WorldSeed::new(1));
    let (mut penned, mut bandits) = (0, 0);
    for kind in [PoiKind::Farm, PoiKind::BanditCamp] {
        for n in 0..10 {
            let site = Site::new(kind, Seed::new(n));
            let poi = Poi {
                kind,
                chunk: ChunkPos { x: 0, y: 0 },
                x: 0,
                y: 0,
                seed: Seed::new(n),
                desert: false,
                roster: shared::mob::Roster::EVERY,
            };
            let level = site.level(0);
            let stairs: Vec<_> = level.stairs.iter().map(|s| (s.x, s.y)).collect();
            let floor = Floor::of(&site, 0);
            let land = world.habitat_of_poi(&poi);
            let there = site_spawns(poi.seed, Lair::of(&poi, floor), &level, &stairs, land);
            let holders = key_holders(&world, &poi, floor, &level, &stairs);
            assert!(holders.iter().all(|mob| !mob.penned && there.contains(mob)));
            penned += there.iter().filter(|mob| mob.penned).count();
            if kind == PoiKind::BanditCamp {
                assert!(!holders.is_empty());
                bandits += holders.len();
            }
        }
    }
    assert!(penned > 0 && bandits > 0);
}
