//! A hireling at a craft from its owner's order (companions' home plan PRs
//! 12a and 12b: Woodwork, Smithing, Leatherwork, Tailoring, Jewellery,
//! Glassblowing, Pottery, Alchemy): each run the order, with its own things
//! standing in for its owner's (`shared::companion::stand_in`), is checked
//! from where it stands and run by the same rules as a player's
//! (`craft_run.rs`). What it makes goes into its pack, the rest to its
//! owner's receive box; what it took from the ground in its reach is told
//! again.

use shared::companion::stand_in::with_stand_ins;
use shared::companion::{Task, Worked};
use shared::item::Item;

use super::craft_run::{run, ticks};
use super::hands::HirelingHands;
use super::run::{Begun, Place};
use super::stand::stand_of;
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::hand_to_receive_box;
use crate::connections::hands::Hands;
use crate::connections::stand::Stand;

/// Hireling `i`'s task for one run, with its stand-ins (`None` if one has
/// none), its hands and stand.
fn ready<'a>(
    client: &'a Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
) -> Option<(Task, HirelingHands, Stand<'a>)> {
    let job = client.companions.kept[i].work.as_ref()?;
    let (task, patterns): (&Task, &[Item]) = (&job.work.task, &job.patterns);
    let mut hands = HirelingHands::of(client, world, i)?;
    let stand = stand_of(client, world, (i, place), hands.size())?;
    hands.reach = stand.reach();
    let lying = |id| hands.lying(world, id).is_some();
    let mut task = with_stand_ins(task, patterns, &hands.gear, lying)?;
    task.set_count(1);
    Some((task, hands, stand))
}

/// The next run's time, if it can be done now.
pub(super) fn begin(
    client: &Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
) -> Option<Begun> {
    let (task, hands, stand) = ready(client, world, i, place)?;
    let ticks = ticks(&task, &hands, stand, world)?;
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
        let (task, mut hands, stand) = ready(client, world, i, place)?;
        let worked = run(&task, (&mut hands, stand), world, tick)?;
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
