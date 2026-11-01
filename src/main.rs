// Release builds are GUI-only; debug builds keep a console for logs (same as Zed).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alert;
mod assets;
mod dialog;
mod engine;
mod media;
mod onboarding;
mod options;
mod player;
mod playlists;
mod prefs;
mod preview;
mod progress;
mod screensaver;
mod settings;
mod streams;
mod theme;
mod window_frame;
mod workspace;

use gpui::{App, Application};

use workspace::Workspace;

/// The display name, set by `build.rs` from the package name.
pub const APP_NAME: &str = env!("APP_NAME");

fn main() {
    Application::new()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            theme::init(cx);
            theme::watch(cx);
            media::init(cx);
            media::init_music(cx);
            progress::init(cx);
            streams::init(cx);
            player::layout::init(cx);
            playlists::init(cx);
            if let Err(reason) = engine::init(cx) {
                eprintln!("{APP_NAME}: playback is unavailable: {reason}");
                engine::set_unavailable(cx, reason);
            } else {
                engine::start_pump(cx);
            }
            quit_when_last_window_closes(cx);

            // The first run shows only the setup. After it, the main window opens.
            if prefs::load().is_some() {
                Workspace::open_window(cx).expect("failed to open main window");
            } else {
                onboarding::open(cx);
            }
            cx.activate(true);
        });
}

/// Windows already exits when the last window closes; macOS and Linux don't.
fn quit_when_last_window_closes(cx: &mut App) {
    cx.on_window_closed(|cx| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}
