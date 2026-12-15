//! Every schedule of the server's app runs single-threaded, on the server's
//! own thread (raised in priority and kept from power throttling:
//! `priority`). Bevy's multi-threaded executor would hand systems to the
//! global compute task pool, which an embedded server shares with the
//! client: under a busy CPU the server's frame then waits behind the
//! client's tasks. The server's own systems are one chain anyway.

use bevy::ecs::schedule::SingleThreadedExecutor;
use bevy::prelude::*;

/// Added by `headless_app`: its `cleanup` runs after every plugin's
/// `build`, even those added after it (the standalone server's log and debug
/// API), so every schedule is made by then (`First` to `Last`, the fixed
/// ones, the debug API's).
pub(crate) struct SingleThreadedPlugin;

impl Plugin for SingleThreadedPlugin {
    fn build(&self, _app: &mut App) {}

    fn cleanup(&self, app: &mut App) {
        let mut schedules = app.world_mut().resource_mut::<Schedules>();
        for (_, schedule) in schedules.iter_mut() {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    }
}

#[cfg(test)]
mod tests;
