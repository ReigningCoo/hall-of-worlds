//! The predators' scenes (Bestiary plan PR 7): a lion pride after a deer herd,
//! a tiger, a leopard and a bear each against a lone player, and a dragon
//! against a group.

use shared::creature::CreatureKind::{Bear, Deer, Dragon, Leopard, Lion, Tiger};

use super::super::bot::Style::{Archer, Caster, Rusher, Watcher};
use super::super::brain::Brain::Predator;
use super::{Scenario, group, scene};

pub(in crate::arena) fn scenes() -> Vec<Scenario> {
    vec![
        scene(
            "pride-and-herd",
            Predator,
            vec![group(Lion, 3, None, true), group(Deer, 6, None, false)],
            vec![Watcher],
            false,
        ),
        scene(
            "tiger-and-rusher",
            Predator,
            vec![group(Tiger, 1, None, true)],
            vec![Rusher],
            true,
        ),
        scene(
            "leopard-and-archer",
            Predator,
            vec![group(Leopard, 1, None, true)],
            vec![Archer],
            true,
        ),
        scene(
            "bear-and-rusher",
            Predator,
            vec![group(Bear, 1, None, true)],
            vec![Rusher],
            true,
        ),
        // Dragons plan PR 4: one is for a group, not for someone alone.
        scene(
            "dragon-and-group",
            Predator,
            vec![group(Dragon, 1, None, true)],
            vec![Rusher, Rusher, Archer, Caster],
            true,
        ),
    ]
}
