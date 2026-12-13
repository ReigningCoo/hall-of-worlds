use super::*;
use crate::site::{Site, SiteLevel};

fn stairs(level: &SiteLevel) -> Vec<(i64, i64)> {
    level.stairs.iter().map(|s| (s.x, s.y)).collect()
}

/// The first rock caves with more than one level, with their deepest level's hive.
fn hives(count: usize) -> Vec<(Seed, SiteLevel, Vec<Spawn>)> {
    let table = Behaviours::built_in_ref();
    let mut found = Vec::new();
    for n in 0..400 {
        let seed = Seed::new(n);
        let site = Site::new(PoiKind::RockCave, seed);
        let levels = site.levels();
        if levels < 2 {
            continue;
        }
        let level = site.level(levels - 1);
        let mobs = hive_spawns(
            seed,
            (levels - 1, levels),
            PoiKind::RockCave,
            &level.level,
            &stairs(&level),
            table,
        );
        if !mobs.is_empty() {
            found.push((seed, level, mobs));
        }
        if found.len() == count {
            break;
        }
    }
    found
}

#[test]
fn a_hive_is_one_queen_and_her_castes_in_one_family() {
    let found = hives(6);
    assert_eq!(found.len(), 6);
    for (_, level, mobs) in &found {
        let queens = mobs
            .iter()
            .filter(|m| m.hive.unwrap().caste == Caste::Queen)
            .count();
        assert_eq!(queens, 1);
        let family = mobs[0].hive.unwrap().family;
        for mob in mobs {
            let hive = mob.hive.unwrap();
            assert_eq!(mob.kind, CreatureKind::GiantAnt);
            assert_eq!(hive.family, family);
            assert!(mob.number >= HIVE_NUMBERS);
            assert!(level.level.is_walkable(mob.position.0, mob.position.1));
            assert_eq!(Caste::of_look(&mob.appearance, mob.kind), Some(hive.caste));
        }
        assert!(mobs.len() > 8, "{}", mobs.len());
        let mut cells: Vec<_> = mobs.iter().map(|m| m.position).collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), mobs.len());
    }
}

#[test]
fn the_queen_is_in_the_chamber_furthest_from_the_stairs() {
    for (_, level, mobs) in hives(4) {
        let from = distances(&level.level, &stairs(&level));
        let queen = mobs[0].position;
        let room = level.level.room(queen.0, queen.1);
        assert!(room.is_some());
        let deepest = (from.iter())
            .filter(|&(&(x, y), _)| level.level.room(x, y).is_some())
            .max_by_key(|&(&cell, &far)| (far, std::cmp::Reverse(cell)))
            .map(|(&(x, y), _)| level.level.room(x, y));
        assert_eq!(deepest, Some(room));
    }
}

#[test]
fn breeds_colour_their_hive_and_red_ones_sting() {
    let breeds = &Behaviours::built_in_ref().of(CreatureKind::GiantAnt).breeds;
    let mut seen = [false; 2];
    for (_, _, mobs) in hives(12) {
        let hive = mobs[0].hive.unwrap();
        let breed = &breeds[hive.breed as usize];
        seen[hive.breed as usize] = true;
        for mob in &mobs {
            let coat = mob.appearance.choice(mob.kind, Trait::CoatColour).unwrap();
            assert_eq!(coat.name, breed.colour);
            assert_eq!(mob.hive.unwrap().sting, breed.sting);
            assert_eq!(mob.gender, Gender::Female);
        }
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn only_a_natural_caves_deepest_level_has_a_hive() {
    let table = Behaviours::built_in_ref();
    let (seed, level, _) = hives(1).remove(0);
    let at = stairs(&level);
    let site = Site::new(PoiKind::RockCave, seed);
    let levels = site.levels();
    let one = |index, kind| hive_spawns(seed, (index, levels), kind, &level.level, &at, table);
    assert!(!one(levels - 1, PoiKind::RockCave).is_empty());
    assert!(one(0, PoiKind::RockCave).is_empty());
    assert!(one(levels - 1, PoiKind::Crypt).is_empty());
    assert!(hive_spawns(seed, (0, 1), PoiKind::RockCave, &level.level, &at, table).is_empty());
}

#[test]
fn the_same_seed_makes_the_same_hive() {
    let (seed, level, mobs) = hives(1).remove(0);
    let site = Site::new(PoiKind::RockCave, seed);
    let levels = site.levels();
    let again = hive_spawns(
        seed,
        (levels - 1, levels),
        PoiKind::RockCave,
        &level.level,
        &stairs(&level),
        Behaviours::built_in_ref(),
    );
    assert_eq!(again, mobs);
}
