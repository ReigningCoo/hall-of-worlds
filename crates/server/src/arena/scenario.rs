//! The arena's scenes: who stands on each side, which brain they test, and
//! whether it is a fair fight (one an ordinary mob should mostly lose, but
//! not at once).

use shared::behaviour::Caste;
use shared::creature::CreatureKind::{self, Goblin, Human, Kobold, Orc, Reindeer, Wolf};
use shared::item::Quality;

use super::bot::Style::{self, Archer, Caster, Rusher, Watcher};
use super::brain::Brain;

/// Some mobs of one kind on the east side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Group {
    pub kind: CreatureKind,
    pub count: usize,
    /// Whether they must know spells (`Some(true)`), must not, or either.
    pub casts: Option<bool>,
    /// Whether the brain being tested is theirs: only these are scored.
    pub tested: bool,
    /// Members of one hive, of this caste and breed, if they are.
    pub hive: Option<HiveGroup>,
    /// A placed band variant of its race (`"bandits"`), if they are one.
    pub band: Option<&'static str>,
}

/// Some members of the scene's one hive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HiveGroup {
    /// Its breed, by its place among its race's breeds (0 black, 1 red).
    pub breed: u8,
    pub caste: Caste,
    /// Stood out on the field away from the nest (`Layout::Passing`).
    pub out: bool,
}

/// How a scene's mobs are set out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Layout {
    /// In a band down the east edge, facing the bots on the west.
    #[default]
    Lines,
    /// A hive: its queen on the east edge, her members round her.
    Nest,
    /// A hive as `Nest`, a group of it `out` on the field's middle, and the
    /// bots walking past them from the north edge to the south.
    Passing,
}

/// One scene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Scenario {
    pub name: &'static str,
    pub brain: Brain,
    pub mobs: Vec<Group>,
    /// The bots on the west side.
    pub bots: Vec<Style>,
    /// A fair fight between mobs and bots: scored for challenge.
    pub fair: bool,
    /// The longest it may last, in seconds.
    pub seconds: u64,
    pub layout: Layout,
    /// The tier of the boss the first tested mob is (`play`'s `boss=`).
    pub boss: Option<Quality>,
    /// How skilled the bots are, in percent (`play`'s `skill=`).
    pub skill: u32,
}

fn group(kind: CreatureKind, count: usize, casts: Option<bool>, tested: bool) -> Group {
    Group {
        kind,
        count,
        casts,
        tested,
        hive: None,
        band: None,
    }
}

/// Some mobs of a placed band (`"bandits"`), none told whether to cast.
fn banded(kind: CreatureKind, key: &'static str, count: usize, tested: bool) -> Group {
    Group {
        band: Some(key),
        ..group(kind, count, None, tested)
    }
}

fn scene(
    name: &'static str,
    brain: Brain,
    mobs: Vec<Group>,
    bots: Vec<Style>,
    fair: bool,
) -> Scenario {
    Scenario {
        name,
        brain,
        mobs,
        bots,
        fair,
        seconds: 90,
        layout: Layout::Lines,
        boss: None,
        skill: super::kit::SKILL,
    }
}

/// Every scene, by brain: herds and wolves, packs, warbands against players
/// of several styles alone and as a small group, and casters.
pub(super) fn all() -> Vec<Scenario> {
    use Brain::{Caster as Casters, Predator, Prey, Warband};
    let no = Some(false);
    let mut scenes = vec![
        scene(
            "herd-and-wolves",
            Prey,
            vec![group(Reindeer, 6, None, true), group(Wolf, 2, None, false)],
            vec![Watcher],
            false,
        ),
        scene(
            "herd-and-hunter",
            Prey,
            vec![group(Reindeer, 5, None, true)],
            vec![Archer],
            false,
        ),
        scene(
            "pack-and-herd",
            Predator,
            vec![group(Wolf, 3, None, true), group(Reindeer, 6, None, false)],
            vec![Watcher],
            false,
        ),
        scene(
            "pack-and-rusher",
            Predator,
            vec![group(Wolf, 2, None, true)],
            vec![Rusher],
            true,
        ),
        scene(
            "pack-and-archer",
            Predator,
            vec![group(Wolf, 2, None, true)],
            vec![Archer],
            true,
        ),
        scene(
            "goblins-and-rusher",
            Warband,
            vec![group(Goblin, 3, no, true)],
            vec![Rusher],
            true,
        ),
        scene(
            "goblins-and-archer",
            Warband,
            vec![group(Goblin, 3, no, true)],
            vec![Archer],
            true,
        ),
        scene(
            "orcs-and-caster",
            Warband,
            vec![group(Orc, 2, no, true)],
            vec![Caster],
            true,
        ),
        scene(
            "orcs-and-group",
            Warband,
            vec![group(Orc, 5, no, true)],
            vec![Rusher, Archer, Caster],
            true,
        ),
        // Bandits with a hedge mage (Bestiary plan PR 3), against a lone
        // player and a small group.
        scene(
            "bandits-and-rusher",
            Warband,
            vec![
                banded(Human, "bandits", 3, true),
                banded(Human, "hedge_mages", 1, false),
            ],
            vec![Rusher],
            true,
        ),
        scene(
            "bandits-and-group",
            Warband,
            vec![
                banded(Human, "bandits", 4, true),
                banded(Human, "hedge_mages", 1, false),
            ],
            vec![Rusher, Archer, Caster],
            true,
        ),
        scene(
            "casters-and-rusher",
            Casters,
            vec![
                group(Goblin, 2, Some(true), true),
                group(Goblin, 2, no, false),
            ],
            vec![Rusher],
            true,
        ),
        scene(
            "casters-and-group",
            Casters,
            vec![
                group(Kobold, 3, Some(true), true),
                group(Kobold, 3, no, false),
            ],
            vec![Rusher, Archer, Caster],
            true,
        ),
    ];
    scenes.extend(hives::scenes());
    scenes.extend(predators::scenes());
    scenes
}

/// The scenes testing `brain`.
pub(super) fn of(brain: Brain) -> Vec<Scenario> {
    all()
        .into_iter()
        .filter(|scene| scene.brain == brain)
        .collect()
}

/// The scene called `name`.
pub(super) fn named(name: &str) -> Option<Scenario> {
    all().into_iter().find(|scene| scene.name == name)
}

pub(super) mod hives;
mod predators;

#[cfg(test)]
mod tests;
