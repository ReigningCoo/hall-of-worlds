//! The predators' scenes (Bestiary plan PR 7): a lion pride after a deer herd,
//! and a tiger, a leopard and a bear each against a lone player.

use shared::creature::CreatureKind::{Bear, Deer, Leopard, Lion, Tiger};

use super::super::bot::Style::{Archer, Rusher, Watcher};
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
    ]
}
