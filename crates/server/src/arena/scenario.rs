//! The arena's scenes: who stands on each side, which brain they test, and
//! whether it is a fair fight (one an ordinary mob should mostly lose, but
//! not at once).

use shared::creature::CreatureKind::{self, Goblin, Kobold, Orc, Reindeer, Wolf};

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
}

fn group(kind: CreatureKind, count: usize, casts: Option<bool>, tested: bool) -> Group {
    Group {
        kind,
        count,
        casts,
        tested,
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
    }
}

/// Every scene, by brain: herds and wolves, packs, warbands against players
/// of several styles alone and as a small group, and casters.
pub(super) fn all() -> Vec<Scenario> {
    use Brain::{Caster as Casters, Predator, Prey, Warband};
    let no = Some(false);
    vec![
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
    ]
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

#[cfg(test)]
mod tests;
