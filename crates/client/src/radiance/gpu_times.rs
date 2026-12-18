//! GPU times of the passes for `client.radiance` (debug builds only): with
//! Bevy's `RenderDiagnosticsPlugin` every 2D pass (all of radiance's) and the
//! main 3D passes are timed, and the last frame's are summed by pass name.

use bevy::diagnostic::DiagnosticsStore;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;

/// Measurements this close to a pass's latest one count as the same frame.
const SAME_FRAME_SECONDS: f32 = 0.002;

pub(super) fn add(app: &mut App) {
    if !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
}

/// Each pass's GPU time in the last frame it was measured, in milliseconds
/// (or the CPU's time recording it, where the GPU can't time passes), by its
/// path less `render/` and `/elapsed_gpu`, and how many times it ran.
pub(super) fn gpu_times(store: &DiagnosticsStore) -> HashMap<String, (f64, usize)> {
    let mut times = HashMap::default();
    for diagnostic in store.iter() {
        let path = diagnostic.path().as_str();
        let Some(name) = path
            .strip_prefix("render/")
            .and_then(|rest| rest.strip_suffix("/elapsed_gpu"))
        else {
            continue;
        };
        let Some(last) = diagnostic.measurements().last().map(|it| it.time) else {
            continue;
        };
        let frame = diagnostic
            .measurements()
            .filter(|it| last.duration_since(it.time).as_secs_f32() <= SAME_FRAME_SECONDS);
        let (sum, count) = frame.fold((0.0, 0), |(sum, count), it| (sum + it.value, count + 1));
        times.insert(name.to_string(), (sum, count));
    }
    times
}
