//! A process running: the panel locks and its steps wash out, then colour
//! fills along them like a progress bar as each run winds up (the server's
//! `AbilityStarted`, kept in `common::OwnAbility`), each step its share of
//! the run's time, through black, white and gold to the product's own
//! colour. What a run made is shown in the box after the last step. It ends
//! when the last run lands, or is called off (moving, harm, Stop or Esc), or
//! if the server never starts it (what is carried changed).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::alchemy::{AlchemySkills, Planned, run_seconds};
use shared::protocol::{Alchemised, Landed, ServerMessage};

use super::bench::Bench;
use super::boxes::FORM;
use super::words::{product_colour, product_item};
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
                ability: Ability::Alchemy,
                ..
            } => running.started = true,
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Alchemy { made, left, .. },
                ..
            } => {
                if let (Alchemised::Made { quality, .. }, Some(planned)) = (made, &running.planned)
                {
                    let planned = Planned {
                        quality: Some(*quality),
                        ..planned.clone()
                    };
                    bench.made = product_item(&planned);
                }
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

/// The wash and the colour fill on each step, each its share of the run's
/// seconds.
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
    let skills = AlchemySkills::of(&sheet.0.skills);
    let mut before = 0.0;
    let spans: Vec<(f32, f32)> = (bench.steps.iter())
        .map(|station| {
            let own = run_seconds(&[station.apparatus], skills).max(1) as f32;
            before += own;
            (before - own, own)
        })
        .collect();
    let product = running
        .and_then(|running| running.planned.as_ref())
        .map(product_colour);
    let state = (FORM, running.is_some(), done);
    paint_fill(state, &spans, product, &mut fills, &mut washes);
}
