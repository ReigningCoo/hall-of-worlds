//! A row running: the panel locks and its steps wash out, then colour fills
//! along them as each run winds up (`common::OwnAbility`), each step its
//! share of the run's seconds (`Tool::seconds`; a melt's by the glass it
//! gives, `melt_seconds`), through black, white and gold to glowing glass.
//! What a run made is shown in the box after the last step. It ends when the
//! last run lands, or is called off (moving, harm, Stop or Esc), or if the
//! server never starts it.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::glassblowing::{GlassChecked, melt_seconds};
use shared::item::Item;
use shared::protocol::{Crafted, Landed};
use shared::skill::Skills;

use super::bench::Bench;
use super::tools::FORM;
use super::words::GLOW;
use crate::common::OwnAbility;
use crate::craft_panel::{Fill, Octagon, RunNews, Wash, paint_fill, run_done};

/// Following the server's answers to the order (`craft_panel::RunNews`).
pub(super) fn follow_run(mut news: RunNews, mut bench: ResMut<Bench>) {
    let mut made_now = None;
    let running = bench.running.as_ref();
    let now = news.follow(running, Ability::Glassblowing, |landed, planned| {
        let Landed::Glass { made, left } = landed else {
            return None;
        };
        made_now = Some(made_shown(made, planned));
        Some(*left)
    });
    if let Some(made) = made_now {
        bench.made = made;
    }
    if let Some(running) = now {
        bench.running = running;
    }
}

/// What a run made, to show after the last step: what Start showed, at the
/// quality the server rolled; nothing on a failure.
fn made_shown(made: &Crafted, planned: Option<&Item>) -> Option<Item> {
    let Crafted::Made { quality, .. } = made else {
        return None;
    };
    let mut item = planned?.clone();
    item.quality = Some(*quality);
    Some(item)
}

/// Each step's seconds in one run: a melt's on the Glass Pot, by the glass
/// it gives; a blowing's each tool's own.
pub(super) fn step_seconds(checked: &GlassChecked, skills: &Skills) -> Vec<u32> {
    match checked {
        GlassChecked::Melt { checked, .. } => vec![melt_seconds(checked.grams, skills)],
        GlassChecked::Blow { parts, .. } => (parts.tools().into_iter())
            .map(|tool| tool.seconds(skills).max(1))
            .collect(),
    }
}

/// The wash and the colour fill on each step, each its share of the run's
/// seconds.
pub(super) fn show_fill(
    bench: Res<Bench>,
    (own, time): (Res<OwnAbility>, Res<Time>),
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
    let mut before = 0.0;
    let spans: Vec<(f32, f32)> = (0..bench.steps.len())
        .map(|at| {
            let own = bench.spans.get(at).copied().unwrap_or(1).max(1) as f32;
            before += own;
            (before - own, own)
        })
        .collect();
    let state = (FORM, running.is_some(), done);
    let colour = running.map(|_| GLOW);
    paint_fill(state, &spans, colour, &mut fills, &mut washes);
}
