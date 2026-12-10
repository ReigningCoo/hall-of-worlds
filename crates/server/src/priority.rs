//! Runs the server's own thread at above-normal priority, so the simulation
//! keeps its 20 ticks a second while something else (a build, say) keeps
//! every core busy. It only matters when the CPU is contended.

use thread_priority::{ThreadPriority, ThreadPriorityValue, set_current_thread_priority};

/// On the platform-independent 0 to 99 scale: Windows' "above normal"
/// (60 to 79); on Linux and macOS a lower niceness, which needs privileges
/// most servers don't have, so it may be refused there.
const ABOVE_NORMAL: u8 = 70;

/// Raises the calling thread's priority. A refusal is logged at `debug` and
/// the server carries on as it was.
pub fn raise_this_thread() {
    let result = ThreadPriorityValue::try_from(ABOVE_NORMAL)
        .map_err(|error| format!("{error:?}"))
        .and_then(|value| {
            set_current_thread_priority(ThreadPriority::Crossplatform(value))
                .map_err(|error| format!("{error:?}"))
        });
    match result {
        Ok(()) => bevy::log::debug!("The server's thread runs at above-normal priority"),
        Err(error) => {
            bevy::log::debug!("The server's thread keeps normal priority ({error})")
        }
    }
}
