//! Keeps the screen awake while a video plays, when the setting asks for it.
//! Windows only; elsewhere this does nothing.

/// Tells the system whether a video is playing. While one plays, the screen
/// stays on and the screensaver waits, if the setting is on.
#[cfg(target_os = "windows")]
pub fn set_playing(playing: bool) {
    use windows::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, EXECUTION_STATE, SetThreadExecutionState,
    };

    let keep_awake = playing && crate::prefs::stop_screensaver();
    let flags = if keep_awake {
        EXECUTION_STATE(ES_CONTINUOUS.0 | ES_DISPLAY_REQUIRED.0)
    } else {
        ES_CONTINUOUS
    };
    // SAFETY: the call only sets this thread's execution state.
    unsafe {
        SetThreadExecutionState(flags);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_playing(_playing: bool) {}
