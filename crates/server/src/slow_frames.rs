//! Warns when a server frame is slow: the time between two frames' starts
//! over Bevy's own 250 ms. The action clock makes the time up
//! (`MOST_CATCH_UP`), but a slow frame means a busy CPU or a slow tick, and
//! steps the client sent may be queueing up meanwhile (`Client::waiting`).

use std::time::Duration;

use bevy::prelude::*;

use crate::Connections;

/// A frame longer than this is warned about (Bevy's own most a frame).
const SLOW: Duration = Duration::from_millis(250);

pub(crate) fn warn_of_slow_frames(real: Res<Time<Real>>, connections: Res<Connections>) {
    let frame = real.delta();
    if frame > SLOW {
        warn!(
            "Slow server frame: {} ms (longest queue of steps waiting: {})",
            frame.as_millis(),
            connections.most_waiting()
        );
    }
}
