use shared::mob::{HIVE_NUMBERS, hive_spawns};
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
            let holders = key_holders(&world, &poi, floor, &level.level, &stairs);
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
