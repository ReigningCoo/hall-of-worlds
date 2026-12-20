use std::sync::Arc;

use super::*;
use crate::creature::CreatureKind;
use crate::door::Swing;
use crate::poi::PoiKind;
use crate::relief::{LevelGround, Relief};
use crate::rng::Seed;
use crate::site::{DEV_AREA_KIND, DEV_AREA_VERSION, DevArea, DevLayout, DevMobs, Generator, Site};

/// Every level of `site` written down and read back, alone and as one
/// area through RON, comes back exactly; the area checks clean and makes a
/// site with the same levels.
fn round_trips(site: &Site, what: &str) {
    let mut area = SavedArea::new("test", site.kind());
    for index in 0..site.levels() {
        let level = site.level(index);
        let saved = SavedLevel::from_site_level(&level, None);
        let back = saved.site_level(index as usize).expect("reads back");
        assert_eq!(back, level, "{what}, level {index}");
        area.levels.push(saved);
    }
    let text = area.to_ron();
    let read = SavedArea::from_ron(&text).expect("RON reads back");
    assert_eq!(read, area, "{what} through RON");
    assert_eq!(read.check(), Vec::new(), "{what} checks clean");
    let made = Site::from_saved(Arc::new(read)).expect("makes a site");
    assert_eq!(made.levels(), site.levels(), "{what}");
    for index in 0..site.levels() {
        assert_eq!(
            made.level(index),
            site.level(index),
            "{what}, level {index}"
        );
    }
}

#[test]
fn every_kind_of_site_round_trips() {
    for kind in PoiKind::ALL {
        for seed in [1, 7] {
            let site = Site::new(kind, Seed::new(seed));
            round_trips(&site, &format!("{kind:?} seed {seed}"));
        }
    }
}

#[test]
fn a_ruin_round_trips() {
    let generator = Generator::for_poi(PoiKind::Castle).with_ruin(3);
    let version = generator.version();
    let site = Site::with_generator(PoiKind::Castle, Seed::new(12), version, generator).unwrap();
    round_trips(&site, "ruined castle");
}

#[test]
fn the_tavern_round_trips() {
    let area = DevArea {
        size: 32,
        layout: DevLayout::Tavern,
        mobs: DevMobs::None,
        seed: 1,
    };
    let generator = Generator::DevArea(area);
    let site = Site::with_generator(DEV_AREA_KIND, Seed::new(1), DEV_AREA_VERSION, generator);
    let site = site.unwrap();
    assert!(
        site.level(0).level.furniture().count() > 20,
        "the tavern is furnished"
    );
    round_trips(&site, "Tavern");
}

#[test]
fn heights_round_trip_and_reach_the_ground() {
    let site = Site::new(PoiKind::Castle, Seed::new(3));
    let level = site.level(0);
    let bounds = level.level.bounds();
    let relief = Relief::from_fn(bounds, |x, y| ((x * 7 + y * 13) % 90) as i32 - 30);
    let saved = SavedLevel::from_site_level(&level, Some(&relief));
    assert_eq!(saved.relief(0), Ok(Some(relief.clone())));
    let mut area = SavedArea::new("hills", PoiKind::Castle);
    area.levels.push(saved);
    area.levels
        .extend((1..site.levels()).map(|i| SavedLevel::from_site_level(&site.level(i), None)));
    let read = SavedArea::from_ron(&area.to_ron()).unwrap();
    let made = Site::from_saved(Arc::new(read)).unwrap();
    assert_eq!(made.saved_relief(0), Some(relief.clone()));
    assert_eq!(made.saved_relief(1), None);
    let params = crate::world::WorldParams::from_seed(Seed::new(1));
    let ground = crate::movement::WorldGround::new(&params);
    let wild = crate::wilderness::Wilderness::new(&params);
    // Made up: a saved site is at no poi, and its ground never asks.
    let poi = crate::poi::Poi {
        kind: PoiKind::Castle,
        chunk: crate::poi::ChunkPos { x: 0, y: 0 },
        x: 0,
        y: 0,
        seed: Seed::new(3),
        desert: false,
        roster: Default::default(),
    };
    let level_ground = LevelGround::of_site(&wild, &ground, (poi, &made), 0, &made.level(0));
    assert_eq!(level_ground, LevelGround::Saved(relief.clone()));
    let drawn = level_ground.relief(&ground, &made.level(0).level, &[]);
    assert_eq!(drawn, Some(relief));
    let upper = LevelGround::of_site(&wild, &ground, (poi, &made), 1, &made.level(1));
    assert_eq!(upper, LevelGround::Flat);
}

/// A tiny hand-written file: only what must be there, a door, a mob and a
/// thing.
#[test]
fn a_hand_written_file_loads() {
    let text = r######"(
        kind: Castle,
        levels: [(
            bounds: (0, 0, 5, 4),
            cells: [
                "#####",
                "#.+.#",
                "#,,,#",
                "##,##",
            ],
            entrance: Some((2, 3)),
            swings: { (2, 1): Closed },
            things: (plants_picked: { (1, 2): 60 }),
            mobs: [(spawn: (kind: Wolf, position: (1, 2)))],
        )],
    )"######;
    let area = SavedArea::from_ron(text).expect("reads");
    assert_eq!(area.version, SAVED_AREA_VERSION);
    assert_eq!(area.check(), Vec::new());
    let site = Site::from_saved(Arc::new(area.clone())).expect("loads");
    let level = site.level(0);
    assert_eq!(level.level.cell(2, 1), crate::dungeon::Cell::Door);
    assert_eq!(level.level.swing(2, 1), Some(Swing::Closed));
    assert!(level.level.is_shut(2, 1));
    assert_eq!(level.entrance, Some((2, 3)));
    let mob = &area.levels[0].mobs[0];
    assert_eq!(mob.spawn.kind, CreatureKind::Wolf);
    assert_eq!(mob.spot(), crate::spot::Spot::middle_of((1, 2)));
    assert_eq!(area.levels[0].things.plants_picked.get(&(1, 2)), Some(&60));
    assert!(!site.is_building() || site.levels() == 1);
}

#[test]
fn things_and_mobs_round_trip_through_ron() {
    let site = Site::new(PoiKind::Castle, Seed::new(5));
    let mut saved = SavedLevel::from_site_level(&site.level(0), None);
    saved.things.plants_picked.insert((2, 2), 120);
    saved.things.trees.insert(
        (3, 4),
        TreeState {
            damage: None,
            felled: Some(99),
        },
    );
    saved.mobs.push(AreaMob {
        spawn: crate::mob::Spawn {
            kind: CreatureKind::Wolf,
            position: (1, 1),
            coins: 12,
            ..Default::default()
        },
        spot: Some(crate::spot::Spot::new(250, 260)),
        ..Default::default()
    });
    let mut area = SavedArea::new("things", PoiKind::Castle);
    area.levels.push(saved);
    let read = SavedArea::from_ron(&area.to_ron()).unwrap();
    assert_eq!(read, area);
}

#[test]
fn every_cell_has_its_own_letter() {
    let mut seen = std::collections::BTreeSet::new();
    for (mark, cell) in legend::STANDARD {
        assert!(seen.insert(mark), "{cell:?}'s letter {mark} is taken");
        assert_eq!(cell_mark(cell), mark, "{cell:?}");
        assert_eq!(standard_cell(mark), Some(cell));
    }
}
