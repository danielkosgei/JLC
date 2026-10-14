//! The media engine: libVLC, loaded at startup, and the one player the app uses.
//!
//! libVLC is looked for next to the exe first, where a release build ships it.
//! In development it falls back to an installed VLC, so `cargo run` works
//! without copying files around.

use std::path::{Path, PathBuf};

use gpui::{App, Global};
use libvlc::{Instance, Player};

/// Where a development build finds an installed VLC.
const INSTALLED_VLC_DLL: &str = r"C:\Program Files\VideoLAN\VLC\libvlc.dll";

pub struct Engine {
    // Read by the playback wiring in phase 1 of docs/wiring-checklist.md.
    #[allow(dead_code)]
    pub player: Player,
}

impl Global for Engine {}

/// Loads libVLC and creates the player. Call once at startup.
pub fn init(cx: &mut App) -> Result<(), String> {
    let dll = find_libvlc().ok_or_else(|| {
        format!("libvlc.dll was not found next to the app or in {INSTALLED_VLC_DLL}")
    })?;

    let lib = libvlc::load(&dll).map_err(|err| err.to_string())?;
    let instance = Instance::new(&lib, &["--no-video-title-show"]).map_err(|err| err.to_string())?;
    let player = Player::new(&instance).map_err(|err| err.to_string())?;

    cx.set_global(Engine { player });
    Ok(())
}

/// The bundled `libvlc.dll` if it exists, else the installed VLC.
fn find_libvlc() -> Option<PathBuf> {
    let bundled = std::env::current_exe()
        .ok()?
        .parent()?
        .join("libvlc.dll");
    if bundled.exists() {
        return Some(bundled);
    }

    let installed = Path::new(INSTALLED_VLC_DLL);
    installed.exists().then(|| installed.to_path_buf())
}
