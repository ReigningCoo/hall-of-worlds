use std::collections::BTreeSet;

use bevy::prelude::Vec3;
use shared::climate::ClimateSample;
use shared::dungeon::{Cell, Level};

use super::super::outdoor_ground::GroundKind;
use super::blades::{Blade, CellGrass, HIGH_PER_CELL, cell_blades};
use super::chunks::{BUILDS_PER_FRAME, keep_nearest};
use super::clumps::clumps_of;
use super::look::Look;
use super::place::{CLEAR, Fill, fill, plant_cells};

const MEADOW: ClimateSample = ClimateSample {
    temperature: 0.6,
    moisture: 0.6,
};

/// A level of 32 × 32 Grass cells.
fn meadow() -> Level {
    let mut level = Level::new(0, 0, 32, 32);
    for y in 0..32 {
        for x in 0..32 {
            level.set(x, y, Cell::Grass);
        }
    }
    level
}

fn grass_of(level: &Level, at: (i64, i64), kind: GroundKind) -> CellGrass {
    CellGrass {
        fill: fill(level, &BTreeSet::new(), Some(kind), 1.0, at),
        kind,
        look: Look::of(MEADOW),
        tree: level.cell(at.0, at.1) == Cell::Tree,
    }
}

fn blades_at(level: &Level, at: (i64, i64), keep: f32) -> Vec<Blade> {
    let mut out = Vec::new();
    let grass = grass_of(level, at, GroundKind::SparseGrass);
    cell_blades(at, grass, keep, &plant_cells(level), clumps_of, &mut out);
    out
}

#[test]
fn no_grass_on_roads_water_or_borders() {
    let mut level = meadow();
    level.set(3, 3, Cell::DirtTrack);
    level.set(4, 3, Cell::Water);
    let borders = BTreeSet::from([(5, 3)]);
    let kind = Some(GroundKind::SparseGrass);
    for at in [(3, 3), (4, 3), (5, 3)] {
        assert_eq!(fill(&level, &borders, kind, 1.0, at), Fill::NONE, "{at:?}");
    }
    assert_eq!(fill(&level, &borders, kind, 1.0, (6, 3)).share, 1.0);
}

#[test]
fn no_grass_on_sand_snow_or_rock() {
    let level = meadow();
    for kind in [
        GroundKind::CoastSand,
        GroundKind::RedSand,
        GroundKind::Snow,
        GroundKind::Rock,
        GroundKind::Cracked,
    ] {
        let fill = fill(&level, &BTreeSet::new(), Some(kind), 1.0, (2, 2));
        assert_eq!(fill, Fill::NONE, "{kind:?}");
    }
    let unknown = fill(&level, &BTreeSet::new(), None, 1.0, (2, 2));
    assert_eq!(unknown, Fill::NONE);
}

#[test]
fn clearings_round_plants_and_fires() {
    let mut level = meadow();
    level.set_campfire(10, 10, Some(3));
    for y in 8..=12 {
        for x in 8..=12 {
            for blade in blades_at(&level, (x, y), 1.0) {
                let dx = (x - 10) as f32 + blade.offset.0;
                let dy = (y - 10) as f32 + blade.offset.1;
                assert!((dx * dx + dy * dy).sqrt() >= CLEAR, "{blade:?}");
            }
        }
    }
}

#[test]
fn the_same_blades_whatever_the_order() {
    let level = meadow();
    let cells: Vec<(i64, i64)> = (0..32).flat_map(|y| (0..32).map(move |x| (x, y))).collect();
    let forwards: Vec<Vec<Blade>> = cells.iter().map(|&at| blades_at(&level, at, 1.0)).collect();
    let mut backwards: Vec<Vec<Blade>> = cells
        .iter()
        .rev()
        .map(|&at| blades_at(&level, at, 1.0))
        .collect();
    backwards.reverse();
    assert_eq!(forwards, backwards);
}

#[test]
fn low_keeps_some_of_high() {
    let level = meadow();
    let high = blades_at(&level, (4, 4), 1.0);
    let low = blades_at(&level, (4, 4), 0.5);
    assert!(low.len() < high.len());
    for blade in &low {
        let same = |other: &&Blade| other.offset == blade.offset;
        assert!(high.iter().any(|other| same(&other)), "{blade:?}");
    }
}

#[test]
fn density_by_cell_kind() {
    let mut level = meadow();
    for y in 0..32 {
        for x in 16..32 {
            level.set(x, y, Cell::Tree);
        }
    }
    let count = |xs: std::ops::Range<i64>| -> f32 {
        let cells = xs.clone().count() * 32;
        let blades: usize = (0..32)
            .flat_map(|y| xs.clone().map(move |x| (x, y)))
            .map(|at| blades_at(&level, at, 1.0).len())
            .sum();
        blades as f32 / cells as f32
    };
    let open = count(0..16);
    let under_trees = count(16..32);
    assert!(open > HIGH_PER_CELL as f32 * 0.9, "{open}");
    assert!((0.3..0.55).contains(&(under_trees / open)), "{under_trees}");
}

#[test]
fn colours_blend_up_from_the_ground() {
    let level = meadow();
    for blade in blades_at(&level, (1, 1), 1.0) {
        assert_ne!(blade.root, blade.tip);
        assert!(blade.root.max_element() > 0.0 && blade.tip != Vec3::ZERO);
    }
}

#[test]
fn chunks_past_a_frames_builds_wait_for_the_next() {
    let all = BUILDS_PER_FRAME as i64 + 2;
    let mut waiting: Vec<i64> = (0..all).rev().collect();
    assert!(keep_nearest(&mut waiting, |far| *far), "two are left");
    assert_eq!(waiting, (0..all - 2).collect::<Vec<i64>>());
    assert!(!keep_nearest(&mut waiting, |far| *far), "none are");
}
