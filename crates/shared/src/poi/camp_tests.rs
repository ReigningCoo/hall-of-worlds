use super::*;
use crate::rng::Seed;
use crate::world::WorldParams;

#[test]
fn camps_are_rare_and_keep_a_few_chunks_from_a_town() {
    let world = WorldParams::from_seed(Seed::new(12345));
    let map = PoiMap::new(&world, world.seed.derive("pois"));
    let chunks = || (-30..30).flat_map(|y| (0..60).map(move |x| ChunkPos { x, y }));
    let pois: Vec<Poi> = chunks().filter_map(|chunk| map.in_chunk(chunk)).collect();
    let camps: Vec<&Poi> = (pois.iter())
        .filter(|poi| poi.kind == PoiKind::BanditCamp)
        .collect();
    assert!(!camps.is_empty(), "no camps in {} pois", pois.len());
    assert!(camps.len() * 40 < pois.len(), "{} camps", camps.len());
    let (near, far) = CAMP_TOWN_DISTANCE;
    for camp in camps {
        let towns_within = |reach: i64| {
            (-reach..=reach).any(|dy| {
                (-reach..=reach).any(|dx| {
                    let at = ChunkPos {
                        x: camp.chunk.x + dx,
                        y: camp.chunk.y + dy,
                    };
                    map.in_chunk(at).is_some_and(|poi| poi.kind.is_town())
                })
            })
        };
        assert!(!towns_within(near - 1), "a town beside {:?}", camp.chunk);
        assert!(towns_within(far), "no town near {:?}", camp.chunk);
    }
}
