//! Runs the server's own thread at above-normal priority, so the simulation
//! keeps its 20 ticks a second while something else (a build, say) keeps
//! every core busy. It only matters when the CPU is contended. On Windows
//! the thread is also kept from power throttling (EcoQoS), which Windows 11
//! may put on a window not in front: slower cores or clocks, which a raised
//! priority doesn't undo.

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
    #[cfg(windows)]
    no_power_throttling();
}

/// Turns power throttling off for the calling thread: execution speed is
/// taken out of Windows' hands (control mask) and set to not throttled
/// (state mask 0). A refusal is logged at `debug`.
#[cfg(windows)]
fn no_power_throttling() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadInformation, THREAD_POWER_THROTTLING_CURRENT_VERSION,
        THREAD_POWER_THROTTLING_EXECUTION_SPEED, THREAD_POWER_THROTTLING_STATE,
        ThreadPowerThrottling,
    };
    let state = THREAD_POWER_THROTTLING_STATE {
        Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: 0,
    };
    // SAFETY: `GetCurrentThread` is a pseudo handle that needs no closing,
    // and `state` is the structure this information class asks for, alive
    // for the call, with its size given.
    let done = unsafe {
        SetThreadInformation(
            GetCurrentThread(),
            ThreadPowerThrottling,
            (&raw const state).cast(),
            size_of::<THREAD_POWER_THROTTLING_STATE>() as u32,
        )
    };
    if done != 0 {
        bevy::log::debug!("The server's thread is kept from power throttling");
    } else {
        bevy::log::debug!(
            "The server's thread may be power throttled ({})",
            std::io::Error::last_os_error()
        );
    }
}
