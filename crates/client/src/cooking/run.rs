//! A process running: the panel locks and its steps wash out, then colour
//! fills along them like a progress bar as each run winds up (the server's
//! `AbilityStarted`, kept in `common::OwnAbility`), each step its share of
//! the run's time in the order they run, through black, white and gold to
//! the first output's own tint. What a run made is shown in the product's
//! frame. It ends when the last run lands, or is called off (moving, harm,
//! Stop or Esc), or if the server never starts it (what is carried changed).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::cooking::CookingSkills;
use shared::protocol::{Cooked, Landed};

use super::bench::Bench;
use super::boxes::FORM;
use super::words::{output_colour, output_item};
use crate::character::CharacterSheet;
use crate::common::OwnAbility;
use crate::craft_panel::{Fill, Octagon, RunNews, Wash, paint_fill, run_done};

/// Following the server's answers to the order (`craft_panel::RunNews`).
pub(super) fn follow_run(mut news: RunNews, mut bench: ResMut<Bench>) {
    let mut made_now = None;
    let running = bench.running.as_ref();
    let now = news.follow(running, Ability::Cook, |landed, planned| {
        if let Landed::Cooked { made, left, .. } = landed {
            let first = planned.and_then(|plan| plan.outputs.first());
            if let (Cooked::Made { quality, count, .. }, Some(output)) = (made, first) {
                let mut item = output_item(output, *quality);
                item.count = *count;
                made_now = Some(Some(item));
            }
            return Some(*left);
        }
        None
    });
    if let Some(made) = made_now {
        bench.made = made;
    }
    if let Some(running) = now {
        bench.running = running;
    }
}

/// The wash and the colour fill on each step, each its share of the run's
/// seconds in the order they run (as `run_seconds` counts).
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
    let skills = CookingSkills::of(&sheet.0.skills);
    let seconds = |at: usize| {
        let step = &bench.steps[at];
        let halves = if step.height > 1 { 3 } else { 2 };
        (step.tool.seconds(skills) * halves / 2).max(1) as f32
    };
    let mut spans = vec![(0.0, 1.0); bench.steps.len()];
    let mut before = 0.0;
    for at in bench.in_order() {
        spans[at] = (before, seconds(at));
        before += seconds(at);
    }
    let product = running
        .and_then(|running| running.planned.as_ref())
        .and_then(|planned| planned.outputs.first())
        .map(output_colour);
    let state = (FORM, running.is_some(), done);
    paint_fill(state, &spans, product, &mut fills, &mut washes);
}
