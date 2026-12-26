use super::*;
use crate::mob::{Floor, Roster};
use crate::pathfinding::Flood;
use crate::site::{Site, SiteLevel};

fn stairs(level: &SiteLevel) -> Vec<(i64, i64)> {
    level.stairs.iter().map(|s| (s.x, s.y)).collect()
}

/// Every level of many caves of `kind`, with the dragon on it if there is one.
fn lairs(kind: PoiKind, caves: u64, roster: Roster) -> Vec<(Floor, SiteLevel, Option<Spawn>)> {
    let mut found = Vec::new();
    for n in 0..caves {
        let seed = Seed::new(n);
        let site = Site::new(kind, seed);
        if site.levels() < LEAST_LEVELS {
            continue;
        }
        for index in 0..site.levels() {
            // The roll is the deepest level's: only one level in all is made.
            let floor = Floor::of(&site, index);
            let level = site.level(index);
            let lair = Lair {
                site: kind,
                floor,
                roster,
            };
            let dragon = dragon_spawn(seed, lair, &level.level, &stairs(&level));
            found.push((floor, level, dragon));
        }
    }
    found
}

#[test]
fn a_dragon_lies_alone_at_the_bottom_of_a_few_deep_caves() {
    let levels = lairs(PoiKind::RockCave, 150, Roster::EVERY);
    let caves = levels.iter().filter(|(floor, ..)| floor.index == 0).count();
    let dragons: Vec<_> = levels.iter().filter(|(.., one)| one.is_some()).collect();
    assert!(
        (3..=caves / 3).contains(&dragons.len()),
        "{} of {caves}",
        dragons.len()
    );
    for (floor, level, dragon) in dragons {
        let dragon = dragon.as_ref().unwrap();
        assert!(floor.index >= 2 && floor.index + 1 == floor.levels);
        assert_eq!(dragon.kind, CreatureKind::Dragon);
        assert_eq!(dragon.number, LAIR_NUMBER);
        for (x, y) in stairs(level) {
            let apart = (x - dragon.position.0)
                .abs()
                .max((y - dragon.position.1).abs());
            assert!(apart >= FROM_WAY_IN);
        }
    }
}

#[test]
fn someone_walking_can_get_to_a_dragon() {
    for (_, level, dragon) in lairs(PoiKind::EarthCave, 150, Roster::EVERY) {
        let Some(dragon) = dragon else { continue };
        let way_in = stairs(&level)[0];
        let mover = (
            crate::creature::Size::Medium,
            crate::clearance::Footing::Walks,
        );
        let mut flood = Flood::new(&level.level, mover, way_in, &Default::default());
        let map = flood.reach(&level.level, dragon.position);
        assert!(
            map.towards(&level.level, dragon.position, |_| true)
                .is_some(),
            "no way from {way_in:?} to {:?}",
            dragon.position
        );
    }
}

#[test]
fn no_dragon_lies_where_none_live_or_in_what_was_built() {
    let none = lairs(PoiKind::RockCave, 60, Roster(0));
    assert!(none.iter().all(|(.., dragon)| dragon.is_none()));
    let crypts = lairs(PoiKind::BloodyCrypt, 60, Roster::EVERY);
    assert!(crypts.iter().all(|(.., dragon)| dragon.is_none()));
}
