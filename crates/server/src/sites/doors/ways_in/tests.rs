use shared::poi::PoiKind;
use shared::rng::Seed;
use shared::site::Site;

use super::*;

/// On every level of caves and buildings, only the ways from the level before
/// it: never the stairs on to the next.
#[test]
fn keys_are_found_from_the_way_in() {
    let mut basements = 0;
    for kind in [PoiKind::Crypt, PoiKind::Castle, PoiKind::HerbalistHut] {
        for n in 0..10 {
            let site = Site::new(kind, Seed::new(n));
            for index in 0..site.levels() {
                let (floor, level) = (Floor::of(&site, index), site.level(index));
                let starts = ways_in(floor, &level);
                assert!(!starts.is_empty());
                if index == 0 {
                    assert_eq!(starts, [level.arrive(Exit::WorldMap)]);
                    continue;
                }
                basements += usize::from(floor.basement);
                let before = if floor.basement { 0 } else { index - 1 };
                for stairs in &level.stairs {
                    let back = stairs.to == Exit::Level(before);
                    assert_eq!(starts.contains(&(stairs.x, stairs.y)), back);
                }
            }
        }
    }
    assert!(basements > 0);
}
