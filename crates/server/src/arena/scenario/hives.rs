//! The hive scenes (mob combat abilities plan PR 14): a small colony of each
//! breed, black and red, against a rusher, an archer and a group of three,
//! and a walker passing one of its workers out on the field without
//! stopping, where the breeds differ: black lets them be, red turns on them.

use shared::behaviour::Caste::{self, Queen, Scout, Soldier, Worker};
use shared::creature::CreatureKind::GiantAnt;

use super::super::bot::Style::{self, Archer, Caster, Rusher, Walker};
use super::super::brain::Brain;
use super::{Group, HiveGroup, Layout, Scenario};

/// Black ants' breed, and red ants'.
pub(in crate::arena) const BLACK: u8 = 0;
pub(in crate::arena) const RED: u8 = 1;

fn ants(breed: u8, caste: Caste, count: usize, out: bool) -> Group {
    Group {
        kind: GiantAnt,
        count,
        casts: None,
        tested: true,
        hive: Some(HiveGroup { breed, caste, out }),
        band: None,
    }
}

/// A small colony of `breed`: the queen, soldiers, workers and a scout as
/// its breed mixes them; smaller still against one player (`few`), as a
/// whole colony beats one at once.
fn colony(breed: u8, few: bool) -> Vec<Group> {
    let (soldiers, workers) = match (breed, few) {
        (RED, false) => (2, 2),
        (RED, true) => (1, 1),
        (_, false) => (1, 3),
        (_, true) => (1, 2),
    };
    vec![
        ants(breed, Queen, 1, false),
        ants(breed, Soldier, soldiers, false),
        ants(breed, Worker, workers, false),
        ants(breed, Scout, 1, false),
    ]
}

fn hive_scene(name: &'static str, breed: u8, bots: Vec<Style>) -> Scenario {
    Scenario {
        name,
        brain: Brain::Hive,
        mobs: colony(breed, bots.len() == 1),
        bots,
        fair: true,
        seconds: 90,
        layout: Layout::Nest,
        boss: None,
        skill: super::super::kit::SKILL,
    }
}

/// A walker going past a worker out on the field, the rest at the nest.
fn passing(name: &'static str, breed: u8) -> Scenario {
    let mut mobs = colony(breed, false);
    mobs.push(ants(breed, Worker, 1, true));
    Scenario {
        name,
        brain: Brain::Hive,
        mobs,
        bots: vec![Walker],
        fair: false,
        seconds: 30,
        layout: Layout::Passing,
        boss: None,
        skill: super::super::kit::SKILL,
    }
}

/// Every hive scene.
pub(super) fn scenes() -> Vec<Scenario> {
    vec![
        hive_scene("black-and-rusher", BLACK, vec![Rusher]),
        hive_scene("red-and-rusher", RED, vec![Rusher]),
        hive_scene("black-and-archer", BLACK, vec![Archer]),
        hive_scene("red-and-archer", RED, vec![Archer]),
        hive_scene("black-and-group", BLACK, vec![Rusher, Archer, Caster]),
        hive_scene("red-and-group", RED, vec![Rusher, Archer, Caster]),
        passing("black-and-walker", BLACK),
        passing("red-and-walker", RED),
    ]
}
