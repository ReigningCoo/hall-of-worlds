//! A hireling at Woodwork, Smithing, Leatherwork or Tailoring (companions'
//! home plan PR 12a): each run the order its owner showed it, with its own
//! things standing in for its owner's (`shared::companion::stand_in`), is
//! checked from where it stands and run by the same rules as a player's
//! (`connections`' `check_*` and `*_run` with its hands). What it makes
//! goes into its pack, the rest to its owner's receive box; what it took
//! from the ground in its reach is told again.

use shared::companion::stand_in::{NamesItems, with_stand_ins};
use shared::companion::{Task, Worked};
use shared::item::Item;

use super::hands::HirelingHands;
use super::run::{Begun, Place};
use super::stand::stand_of;
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::hand_to_receive_box;
use crate::connections::hands::Hands;
use crate::connections::leatherwork::{check_leatherwork, leatherwork_run};
use crate::connections::smith::{check_smith, smith_run};
use crate::connections::stand::Stand;
use crate::connections::tailor::{check_tailor, tailor_run, tailor_ticks};
use crate::connections::woodwork::{check_woodwork, woodwork_run};

/// One run of `order`, with the hireling's stand-ins.
fn one_run<O: NamesItems + Clone>(
    order: &O,
    patterns: &[Item],
    hands: &HirelingHands,
    world: &mut ServerWorld,
    count: impl Fn(&mut O),
) -> Option<O> {
    let mut order = with_stand_ins(order, patterns, &hands.gear, |id| {
        hands.lying(world, id).is_some()
    })?;
    count(&mut order);
    Some(order)
}

/// Hireling `i`'s task, the owner's patterns, its hands and stand.
fn ready<'a>(
    client: &'a Client,
    world: &ServerWorld,
    i: usize,
    place: Place,
) -> Option<(Task, Vec<Item>, HirelingHands, Stand<'a>)> {
    let job = client.companions.kept[i].work.as_ref()?;
    let (task, patterns) = (job.work.task.clone(), job.patterns.clone());
    let mut hands = HirelingHands::of(client, world, i)?;
    let stand = stand_of(client, world, (i, place), hands.size())?;
    hands.reach = stand.reach();
    Some((task, patterns, hands, stand))
}

/// The next run's time, if it can be done now.
pub(super) fn begin(
    client: &Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
) -> Option<Begun> {
    let (task, patterns, hands, stand) = ready(client, world, i, place)?;
    let skills = &hands.skills;
    let ticks = match &task {
        Task::Woodwork(order) => {
            let order = one_run(&**order, &patterns, &hands, world, |o| o.count = 1)?;
            check_woodwork(stand, &hands, world, &order)?;
            shared::woodwork::run_ticks(&order, skills)
        }
        Task::Smith(order) => {
            let order = one_run(&**order, &patterns, &hands, world, |o| o.count = 1)?;
            check_smith(stand, &hands, world, &order)?.1.ticks()
        }
        Task::Leatherwork(order) => {
            let order = one_run(&**order, &patterns, &hands, world, |o| o.count = 1)?;
            check_leatherwork(stand, &hands, world, &order)?;
            shared::leatherwork::run_ticks(&order, skills)
        }
        Task::Tailor(order) => {
            let order = one_run(&**order, &patterns, &hands, world, |o| o.count = 1)?;
            let (here, checked) = check_tailor(stand, &hands, world, &order)?;
            tailor_ticks(&here, &checked, skills)
        }
        Task::Cook { .. } | Task::Repair { .. } => return None,
    };
    Some(Begun { ticks })
}

/// The run landed: done with what it carries and what lies by it now, or
/// `None` if that changed.
pub(super) fn land(
    client: &mut Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
    tick: u64,
) -> Option<Worked> {
    let (hands, worked) = {
        let (task, patterns, mut hands, stand) = ready(client, world, i, place)?;
        let worked = run(&task, &patterns, (&mut hands, stand), world, tick)?;
        (hands, worked)
    };
    let HirelingHands {
        gear,
        book,
        practised,
        spilled,
        ground_changed,
        ..
    } = hands;
    client.companions.kept[i].save.recipes = book;
    super::keep_worked(client, world, i, gear, &practised, tick);
    let _ = hand_to_receive_box(client, spilled);
    client.ground_told.again |= ground_changed;
    Some(worked)
}

/// Checks and does one run of `task`.
fn run(
    task: &Task,
    patterns: &[Item],
    (hands, stand): (&mut HirelingHands, Stand),
    world: &mut ServerWorld,
    tick: u64,
) -> Option<Worked> {
    Some(match task {
        Task::Woodwork(order) => {
            let order = one_run(&**order, patterns, hands, world, |o| o.count = 1)?;
            let (here, checked) = check_woodwork(stand, hands, world, &order)?;
            Worked::Woodworked(woodwork_run(hands, world, (&here, checked), tick)?)
        }
        Task::Smith(order) => {
            let order = one_run(&**order, patterns, hands, world, |o| o.count = 1)?;
            let (here, checked) = check_smith(stand, hands, world, &order)?;
            Worked::Smithed(smith_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Leatherwork(order) => {
            let order = one_run(&**order, patterns, hands, world, |o| o.count = 1)?;
            let checked = check_leatherwork(stand, hands, world, &order)?;
            Worked::Leathered(leatherwork_run(hands, world, checked, tick)?)
        }
        Task::Tailor(order) => {
            let order = one_run(&**order, patterns, hands, world, |o| o.count = 1)?;
            let (here, checked) = check_tailor(stand, hands, world, &order)?;
            Worked::Tailored(tailor_run(hands, world, (&here, &checked), tick)?)
        }
        Task::Cook { .. } | Task::Repair { .. } => return None,
    })
}
