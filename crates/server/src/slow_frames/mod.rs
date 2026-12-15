//! Warns when a server frame is slow: the time between two frames' starts
//! over Bevy's own 250 ms. The action clock makes the time up
//! (`MOST_CATCH_UP`), but a slow frame means a busy CPU or a slow tick, and
//! steps the client sent may be queueing up meanwhile (`Client::waiting`).
//! The warning says where the frame's time went (`marks`).

mod marks;

use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::time::TimeSystems;

use crate::Connections;

use marks::{Frame, FrameMarks};
pub(crate) use marks::{close_group, open_update};

/// A frame longer than this is warned about (Bevy's own most a frame).
const SLOW: Duration = Duration::from_millis(250);

/// The marks along each frame and the warning, at the start of the next
/// frame, once the slow one is over. `Update`'s chain adds its own marks:
/// `open_update` first, then `close_group` after each group.
pub(crate) struct SlowFramesPlugin;

impl Plugin for SlowFramesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FrameMarks>()
            .add_systems(
                First,
                (
                    marks::begin_frame.before(TimeSystems),
                    warn_of_slow_frames.after(TimeSystems),
                ),
            )
            .add_systems(Last, marks::end_frame);
    }
}

fn warn_of_slow_frames(
    real: Res<Time<Real>>,
    marks: Res<FrameMarks>,
    connections: Res<Connections>,
) {
    let frame = real.delta();
    if frame > SLOW {
        warn!(
            "Slow server frame: {} ms{} (longest queue of steps waiting: {})",
            frame.as_millis(),
            split(marks.last, marks.start()),
            connections.most_waiting()
        );
    }
}

/// Where the last frame's time went, from its marks and this frame's start.
fn split(last: Option<Frame>, start: Option<Instant>) -> String {
    let (Some(last), Some(start)) = (last, start) else {
        return String::new();
    };
    let between = start.saturating_duration_since(last.end);
    let other = last.work.saturating_sub(last.update);
    format!(
        ": Update {} ms (slowest {} {} ms), other schedules {} ms, between frames {} ms",
        last.update.as_millis(),
        last.slowest.0,
        last.slowest.1.as_millis(),
        other.as_millis(),
        between.as_millis()
    )
}

#[cfg(test)]
mod tests;
