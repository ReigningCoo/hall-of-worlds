//! One run of a craft's order for a hireling (`crafts.rs`), by each
//! craft's own check and run (`connections`' `check_*` and `*_run`, any
//! `Stand` and `Hands`): how long it takes, and doing it.

use shared::companion::{Task, Worked};

use super::hands::HirelingHands;
use crate::ServerWorld;
use crate::connections::alchemy::{alchemy_run, alchemy_ticks, check_alchemy};
use crate::connections::glass_pottery::{check_glass, check_pottery, glass_run, pottery_run};
use crate::connections::jewellery::{
    at_lapidary, check_jewellery, jewellery_run, jewellery_ticks, learn_gem_cutting,
};
use crate::connections::leatherwork::{check_leatherwork, leatherwork_run};
use crate::connections::smith::{check_smith, smith_run};
use crate::connections::stand::Stand;
use crate::connections::tailor::{check_tailor, tailor_run, tailor_ticks};
use crate::connections::woodwork::{check_woodwork, woodwork_run};

/// How long one run of `task` takes, if it can be done now.
pub(super) fn ticks(
    task: &Task,
    hands: &HirelingHands,
    stand: Stand,
    world: &mut ServerWorld,
) -> Option<u64> {
    let skills = &hands.skills;
    Some(match task {
        Task::Woodwork(order) => {
            check_woodwork(stand, hands, world, order)?;
            shared::woodwork::run_ticks(order, skills)
        }
        Task::Smith(order) => check_smith(stand, hands, world, order)?.1.ticks(),
        Task::Leatherwork(order) => {
            check_leatherwork(stand, hands, world, order)?;
            shared::leatherwork::run_ticks(order, skills)
        }
        Task::Tailor(order) => {
            let (here, checked) = check_tailor(stand, hands, world, order)?;
            tailor_ticks(&here, &checked, skills)
        }
        Task::Jewellery(order) => {
            let (_, checked) = check_jewellery(stand, hands, world, order)?;
            jewellery_ticks(&checked, skills)
        }
        Task::Glassblow(order) => check_glass(stand, hands, world, order)?.1.ticks(skills),
        Task::Pottery(order) => check_pottery(stand, hands, world, order)?.1.ticks(skills),
        Task::Alchemy(order) => {
            check_alchemy(stand, hands, world, order)?;
            alchemy_ticks(order, skills)
        }
        Task::Cook { .. } | Task::Repair { .. } => return None,
    })
}

/// Checks and does one run of `task`.
pub(super) fn run(
    task: &Task,
    (hands, stand): (&mut HirelingHands, Stand),
    world: &mut ServerWorld,
    tick: u64,
) -> Option<Worked> {
    Some(match task {
        Task::Woodwork(order) => {
            let (here, checked) = check_woodwork(stand, hands, world, order)?;
            Worked::Woodworked(woodwork_run(hands, world, (&here, checked), tick)?)
        }
        Task::Smith(order) => {
            let (here, checked) = check_smith(stand, hands, world, order)?;
            Worked::Smithed(smith_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Leatherwork(order) => {
            let checked = check_leatherwork(stand, hands, world, order)?;
            Worked::Leathered(leatherwork_run(hands, world, checked, tick)?)
        }
        Task::Tailor(order) => {
            let (here, checked) = check_tailor(stand, hands, world, order)?;
            Worked::Tailored(tailor_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Jewellery(order) => {
            let lapidary = at_lapidary(stand, world, order);
            learn_gem_cutting(hands, lapidary, tick);
            let (here, checked) = check_jewellery(stand, hands, world, order)?;
            Worked::Jewelled(jewellery_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Glassblow(order) => {
            let (here, checked) = check_glass(stand, hands, world, order)?;
            Worked::Glassblown(glass_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Pottery(order) => {
            let (here, checked) = check_pottery(stand, hands, world, order)?;
            Worked::Potted(pottery_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Alchemy(order) => {
            let here = check_alchemy(stand, hands, world, order)?;
            Worked::Alchemised(alchemy_run(hands, world, (order, &here), tick).0)
        }
        Task::Cook { .. } | Task::Repair { .. } => return None,
    })
}
