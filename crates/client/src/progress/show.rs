//! Showing the bars: how full each is and its words, timed ones finishing by
//! themselves, faded ones going, and each sliding to its place in the stack.

use bevy::prelude::*;

use super::bars::{Bar, Bars};
use super::markup::{BELOW, HEIGHT, STRIDE, TOP, id_of};
use crate::common::ProgressStack;
use crate::dom::Dom;

/// How long a finished bar takes to fade out and go, in seconds.
pub(super) const FADE: f64 = 1.0;
/// How quickly a bar slides to its place: the share of the way left it goes
/// in a second is `1 - e^-SLIDE`.
const SLIDE: f32 = 12.0;
/// Close enough to its place to stop sliding, in interface pixels.
const NEAR: f32 = 0.25;

/// Where the bar at `index` in the stack has its top.
pub(super) fn place_of(index: usize) -> f32 {
    TOP + STRIDE * index as f32
}

/// The room the bars take, from where they are shown.
pub(super) fn stack_of(tops: impl Iterator<Item = f32>) -> f32 {
    let lowest = tops.fold(None, |lowest: Option<f32>, top| {
        Some(lowest.map_or(top, |lowest| lowest.max(top)))
    });
    lowest.map_or(0.0, |top| top + HEIGHT + BELOW - TOP)
}

/// Where a bar's top goes from `from` towards `to` in `delta` seconds.
pub(super) fn slid(from: f32, to: f32, delta: f32) -> f32 {
    let moved = from + (to - from) * (1.0 - (-SLIDE * delta).exp());
    if (to - moved).abs() < NEAR { to } else { moved }
}

pub(super) fn show_bars(
    time: Res<Time>,
    mut bars: ResMut<Bars>,
    mut stack: ResMut<ProgressStack>,
    mut dom: Dom,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    // Timed bars filled up finish by themselves; faded ones go.
    for bar in &mut bars.open {
        if bar.going.is_none() && matches!(bar.fill, crate::common::ProgressFill::Timed { .. }) {
            bar.going = (bar.share(now) >= 1.0).then_some(now);
        }
    }
    bars.open.retain(|bar| {
        let gone = bar.going.is_some_and(|since| now - since >= FADE);
        if gone {
            commands.entity(bar.document).despawn();
        }
        !gone
    });
    let delta = time.delta_secs();
    for (index, bar) in bars.open.iter_mut().enumerate() {
        show_bar(bar, place_of(index), now, delta, &mut dom);
    }
    let room = stack_of(bars.open.iter().filter_map(|bar| bar.top));
    if stack.0 != room {
        stack.0 = room;
    }
}

/// Sets a bar's place, share and words where they have changed.
fn show_bar(bar: &mut Bar, place: f32, now: f64, delta: f32, dom: &mut Dom) {
    let top = bar.top.map_or(place, |top| slid(top, place, delta));
    if bar.top != Some(top) {
        if bar.top.is_none() {
            dom.set_flag(&id_of(bar.id, "row"), "hidden", false);
        }
        bar.top = Some(top);
        dom.set(&id_of(bar.id, "row"), "top", &top.to_string());
    }
    let share = bar.share(now);
    if bar
        .shown_share
        .is_none_or(|shown| (shown - share).abs() > 0.001)
    {
        bar.shown_share = Some(share);
        dom.set(&id_of(bar.id, "bar"), "value", &share.to_string());
    }
    if bar.shown_text.as_ref() != Some(&bar.text) {
        bar.shown_text = Some(bar.text.clone());
        dom.set_text(&id_of(bar.id, "bar"), bar.text.clone());
    }
}
