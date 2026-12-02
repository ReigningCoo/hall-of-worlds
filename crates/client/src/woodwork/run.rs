//! A row running: the panel locks and its steps wash out, then colour fills
//! along them as each run winds up (`common::OwnAbility`), each step its
//! share of the run's seconds (`shared::woodwork::Tool::seconds`), through
//! black, white and gold to a warm wood. What a run made is shown in the
//! box after the last step. It ends when the last run lands, or is called
//! off (moving, harm, Stop or Esc), or if the server never starts it.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::protocol::{Landed, ServerMessage, Woodworked};
use shared::woodwork::FINISH_SECONDS;

use super::bench::{Bench, Kind};
use super::tools::FORM;
use super::words::WOOD;
use crate::character::CharacterSheet;
use crate::common::OwnAbility;
use crate::connection::FromServer;
use crate::craft_panel::{Fill, Octagon, Wash, paint_fill, run_done};

/// Following the server's answers to the order.
pub(super) fn follow_run(
    mut from_server: MessageReader<FromServer>,
    mut bench: ResMut<Bench>,
    time: Res<Time>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        let Some(mut running) = bench.running.clone() else {
            continue;
        };
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability: Ability::Woodwork,
                ..
            } => running.started = true,
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Woodwork { made, left },
                ..
            } => {
                bench.made = made_shown(*made, running.planned.as_ref());
                if *left == 0 {
                    bench.running = None;
                    continue;
                }
                // The next run is asked for by the server itself.
                (running.started, running.asked) = (false, now);
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Cancelled,
                ..
            } => {
                bench.running = None;
                continue;
            }
            _ => continue,
        }
        bench.running = Some(running);
    }
    let gave_up = (bench.running.as_ref()).is_some_and(|r| r.given_up(now));
    if gave_up {
        bench.running = None;
    }
}

/// What a run made, to show after the last step: what Start showed, at the
/// quality the server rolled.
fn made_shown(
    made: Woodworked,
    planned: Option<&shared::item::Item>,
) -> Option<shared::item::Item> {
    let mut item = planned?.clone();
    match made {
        Woodworked::Failed => return None,
        Woodworked::Processed { .. } => {}
        Woodworked::Made { quality, .. } => item.quality = Some(quality),
    }
    Some(item)
}

/// The wash and the colour fill on each step, each its share of the run's
/// seconds (a finish a last share on the last step).
pub(super) fn show_fill(
    bench: Res<Bench>,
    (own, sheet, time): (Res<OwnAbility>, Res<CharacterSheet>, Res<Time>),
    mut fills: Query<(&Fill, &mut Octagon), Without<Wash>>,
    mut washes: Query<(&Wash, &mut Octagon), Without<Fill>>,
    added: Query<(), Added<Fill>>,
    mut was_running: Local<bool>,
) {
    let running = bench.running.as_ref();
    if running.is_none() && !*was_running && added.is_empty() {
        return;
    }
    *was_running = running.is_some();
    let started = running.is_some_and(|running| running.started);
    let done = run_done(started, &own, time.elapsed_secs_f64());
    let finish = !bench.all(Kind::Finish).is_empty() && bench.draft.is_some();
    let last = bench.steps.len().saturating_sub(1);
    let mut before = 0.0;
    let spans: Vec<(f32, f32)> = (bench.steps.iter().enumerate())
        .map(|(at, station)| {
            let mut own = station.tool.seconds(&sheet.0.skills).max(1) as f32;
            if finish && at == last {
                own += FINISH_SECONDS as f32;
            }
            before += own;
            (before - own, own)
        })
        .collect();
    let state = (FORM, running.is_some(), done);
    let colour = running.map(|_| WOOD);
    paint_fill(state, &spans, colour, &mut fills, &mut washes);
}
