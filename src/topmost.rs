//! Keeps the windows above other windows, when the setting asks for it. Windows
//! only; elsewhere this does nothing.

use gpui::{App, Window};

/// Puts `window` above the other windows, or back among them.
#[cfg(target_os = "windows")]
pub fn set(window: &Window, on: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{
            HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
        },
    };

    // Called on the trait, since gpui's own `window_handle` returns its own type.
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
    let order = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
    // SAFETY: the window is open, so its handle is valid. Only the stacking
    // order changes; the position and size are kept.
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(order),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set(_window: &Window, _on: bool) {}

/// Applies the saved setting to every open window.
pub fn apply_to_all(cx: &mut App) {
    let on = crate::prefs::keep_above();
    for handle in cx.windows() {
        let _ = handle.update(cx, |_, window, _| set(window, on));
    }
}
