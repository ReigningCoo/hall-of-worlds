//! A line in the view's stats (`common::ViewStats`): whether radiance draws,
//! its sizes, and the frame time, smoothed, to compare Cells and Radiance.

use bevy::prelude::*;

use super::setting::drawing;
use super::tuning::{Tuning, base_probes};
use crate::common::{RadianceLight, ViewStats};
use crate::dungeon_map::radiance_floors::ProbeGrid;

/// How often the line is written again, in seconds.
const EVERY: f32 = 0.5;

/// The frame time in milliseconds, smoothed over about 20 frames; also for
/// the debug API.
#[derive(Resource, Default)]
pub(super) struct FrameTime(pub(super) f32);

/// Puts the line at the end of the stats, replacing the last one.
pub(super) fn add_stats(
    time: Res<Time>,
    (tuning, grid): (Res<Tuning>, Res<ProbeGrid>),
    light: Res<RadianceLight>,
    mut stats: ResMut<ViewStats>,
    mut frame: ResMut<FrameTime>,
    mut since: Local<f32>,
) {
    let ms = time.delta_secs() * 1000.0;
    frame.0 += (ms - frame.0) * 0.05;
    *since += time.delta_secs();
    if *since < EVERY && stats.summary.contains(", radiance") {
        return;
    }
    *since = 0.0;
    let probes = base_probes(&grid);
    let line = if drawing(&light) {
        format!(
            ", radiance {}×{} probes ({} a cell, ×{}) {} cascades",
            probes.x, probes.y, tuning.per_cell, tuning.branching, tuning.cascades
        )
    } else {
        ", radiance off".to_string()
    };
    let before = stats.summary.split(", radiance").next().unwrap_or_default();
    let summary = format!("{before}{line}, frame {:.2} ms", frame.0);
    stats.summary = summary;
}
