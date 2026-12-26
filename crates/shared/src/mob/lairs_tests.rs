use super::*;

/// Every kind that may be on this level of a kind of site, every kind living.
fn on(site: PoiKind, floor: Floor) -> Vec<CreatureKind> {
    let lair = Lair {
        site,
        floor,
        roster: Roster::EVERY,
    };
    lair.kinds().into_iter().map(|(kind, _)| kind).collect()
}

fn floor(index: u32, levels: u32, basement: bool) -> Floor {
    Floor {
        index,
        levels,
        basement,
    }
}

#[test]
fn every_site_has_someone_on_every_level() {
    for site in PoiKind::ALL {
        for levels in 1..6 {
            for index in 0..levels {
                for basement in [false, true] {
                    let here = on(site, floor(index, levels, basement));
                    assert!(!here.is_empty(), "{site:?} {index} of {levels}");
                }
            }
        }
    }
}

#[test]
fn towns_and_farms_keep_their_own() {
    assert_eq!(
        who_lives_in(PoiKind::City, Roster(0)),
        vec![(CreatureKind::Beggar, 100)]
    );
    let farm: Vec<_> = (who_lives_in(PoiKind::Farm, Roster(0)).into_iter())
        .map(|(kind, _)| kind)
        .collect();
    assert_eq!(
        farm,
        [
            CreatureKind::Chicken,
            CreatureKind::Horse,
            CreatureKind::Cattle
        ]
    );
}

#[test]
fn driders_live_only_deep_in_rock_caves() {
    let drider = CreatureKind::Drider;
    assert!(!on(PoiKind::RockCave, floor(0, 4, false)).contains(&drider));
    assert!(!on(PoiKind::RockCave, floor(1, 4, false)).contains(&drider));
    assert!(on(PoiKind::RockCave, floor(2, 4, false)).contains(&drider));
    assert!(on(PoiKind::RockCave, floor(3, 4, false)).contains(&drider));
    assert!(!on(PoiKind::EarthCave, floor(2, 3, false)).contains(&drider));
}

#[test]
fn minotaurs_live_in_castle_basements_and_large_ruins() {
    let minotaur = CreatureKind::Minotaur;
    for castle in [PoiKind::Castle, PoiKind::Fort] {
        assert!(!on(castle, floor(0, 4, false)).contains(&minotaur));
        assert!(on(castle, floor(3, 4, true)).contains(&minotaur));
    }
    assert!(!on(PoiKind::Ruins, floor(0, 2, false)).contains(&minotaur));
    assert!(on(PoiKind::Ruins, floor(0, 3, false)).contains(&minotaur));
    assert!(!on(PoiKind::StoneTower, floor(3, 4, true)).contains(&minotaur));
}

#[test]
fn scorpion_men_live_in_sand_pyramids() {
    let scorpion = CreatureKind::ScorpionMan;
    assert!(on(PoiKind::SandPyramid, floor(0, 3, false)).contains(&scorpion));
    assert!(!on(PoiKind::StonePyramid, floor(0, 3, false)).contains(&scorpion));
    assert!(!on(PoiKind::Crypt, floor(0, 3, false)).contains(&scorpion));
}

#[test]
fn giant_spiders_lurk_in_caves_and_ruins_and_scorpions_in_sand_pyramids() {
    let spider = CreatureKind::GiantSpider;
    // Below the first level of caves and ruins (rock caves with the driders),
    // never on it, so quests never ask for them.
    for site in [PoiKind::RockCave, PoiKind::EarthCave, PoiKind::Crypt] {
        assert!(!on(site, floor(0, 4, false)).contains(&spider), "{site:?}");
        assert!(on(site, floor(1, 4, false)).contains(&spider), "{site:?}");
    }
    assert!(!on(PoiKind::SandPyramid, floor(1, 3, false)).contains(&spider));
    let scorpion = CreatureKind::GiantScorpion;
    assert!(!on(PoiKind::SandPyramid, floor(0, 3, false)).contains(&scorpion));
    assert!(on(PoiKind::SandPyramid, floor(1, 3, false)).contains(&scorpion));
    assert!(!on(PoiKind::RockCave, floor(2, 4, false)).contains(&scorpion));
    assert!(!on(PoiKind::Castle, floor(0, 3, false)).contains(&scorpion));
}

#[test]
fn quests_ask_only_for_those_on_every_level() {
    for site in PoiKind::ALL {
        let asked = who_lives_in(site, Roster::EVERY);
        let first = on(site, Floor::plain(0));
        assert!(
            asked.iter().all(|(kind, _)| first.contains(kind)),
            "{site:?}"
        );
    }
    let castle = who_lives_in(PoiKind::Castle, Roster::EVERY);
    assert!(
        castle
            .iter()
            .all(|&(kind, _)| kind != CreatureKind::Minotaur)
    );
}

#[test]
fn a_planet_without_a_kind_has_none_in_its_lairs() {
    let no_minotaurs = (Roster::bits_of(CreatureKind::Minotaur).unwrap().iter())
        .fold(Roster::EVERY.0, |mask, &bit| mask & !(1 << bit));
    let lair = Lair {
        site: PoiKind::Castle,
        floor: floor(3, 4, true),
        roster: Roster(no_minotaurs),
    };
    let kinds = lair.kinds();
    assert!(!kinds.is_empty());
    assert!(
        kinds
            .iter()
            .all(|&(kind, _)| kind != CreatureKind::Minotaur)
    );
}

#[test]
fn a_site_whose_kinds_all_are_missing_keeps_its_whole_row() {
    // Kept chickens live everywhere, so a lair is never left empty; with
    // nothing at all on the planet, the row is still there.
    let lair = Lair {
        site: PoiKind::SandPyramid,
        floor: Floor::plain(0),
        roster: Roster(0),
    };
    let kinds: Vec<_> = lair.kinds().into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(kinds, [CreatureKind::Chicken]);
}

#[test]
fn giant_beetles_and_centipedes_keep_below_the_first_level_of_caves() {
    for kind in [CreatureKind::GiantBeetle, CreatureKind::GiantCentipede] {
        for site in [PoiKind::RockCave, PoiKind::EarthCave] {
            assert!(!on(site, floor(0, 4, false)).contains(&kind), "{site:?}");
            assert!(on(site, floor(1, 4, false)).contains(&kind), "{site:?}");
        }
        assert!(!on(PoiKind::Castle, floor(1, 3, false)).contains(&kind));
        assert!(!on(PoiKind::SandPyramid, floor(1, 3, false)).contains(&kind));
    }
    assert!(on(PoiKind::Crypt, floor(1, 3, false)).contains(&CreatureKind::GiantCentipede));
}

#[test]
fn snakes_keep_below_the_first_level_and_pythons_to_large_ruins() {
    let viper = CreatureKind::Viper;
    let python = CreatureKind::Python;
    assert!(!on(PoiKind::EarthCave, floor(0, 4, false)).contains(&viper));
    assert!(on(PoiKind::EarthCave, floor(1, 4, false)).contains(&viper));
    assert!(on(PoiKind::Crypt, floor(1, 3, false)).contains(&viper));
    assert!(on(PoiKind::Crypt, floor(1, 3, false)).contains(&python));
    assert!(!on(PoiKind::Crypt, floor(1, 2, false)).contains(&python));
    assert!(!on(PoiKind::Crypt, floor(0, 3, false)).contains(&python));
}

#[test]
fn wyrms_lie_deep_in_caves_alone() {
    let wyrm = CreatureKind::Wyrm;
    for cave in [PoiKind::EarthCave, PoiKind::RockCave] {
        assert!(!on(cave, floor(1, 4, false)).contains(&wyrm), "{cave:?}");
        assert!(on(cave, floor(2, 4, false)).contains(&wyrm), "{cave:?}");
    }
    assert!(!on(PoiKind::Crypt, floor(2, 4, false)).contains(&wyrm));
}

#[test]
fn oozes_and_slimes_keep_below_the_first_level_and_oozes_to_large_crypts() {
    let ooze = CreatureKind::Ooze;
    let slime = CreatureKind::Slime;
    for site in [PoiKind::EarthCave, PoiKind::RockCave, PoiKind::StonePyramid] {
        for kind in [ooze, slime] {
            assert!(!on(site, floor(0, 4, false)).contains(&kind), "{site:?}");
            assert!(on(site, floor(1, 4, false)).contains(&kind), "{site:?}");
        }
    }
    assert!(on(PoiKind::Crypt, floor(1, 2, false)).contains(&slime));
    assert!(!on(PoiKind::Crypt, floor(1, 2, false)).contains(&ooze));
    assert!(on(PoiKind::Crypt, floor(1, 3, false)).contains(&ooze));
    assert!(!on(PoiKind::Castle, floor(1, 3, false)).contains(&ooze));
}

#[test]
fn floating_eyes_keep_below_the_first_level_and_up_towers() {
    let eye = CreatureKind::FloatingEye;
    for site in [
        PoiKind::RockCave,
        PoiKind::StoneTower,
        PoiKind::StonePyramid,
    ] {
        assert!(!on(site, floor(0, 4, false)).contains(&eye), "{site:?}");
        assert!(on(site, floor(1, 4, false)).contains(&eye), "{site:?}");
    }
    assert!(!on(PoiKind::Crypt, floor(1, 3, false)).contains(&eye));
    assert!(!on(PoiKind::Castle, floor(1, 3, false)).contains(&eye));
}
