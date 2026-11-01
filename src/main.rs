// Release builds are GUI-only; debug builds keep a console for logs (same as Zed).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alert;
mod assets;
mod dialog;
mod engine;
mod handoff;
mod logfile;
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
mod topmost;
mod window_frame;
mod workspace;

use std::{
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
    time::Duration,
};

use gpui::{App, Application, AsyncApp};

use workspace::Workspace;

/// The display name, set by `build.rs` from the package name.
pub const APP_NAME: &str = env!("APP_NAME");

/// How often a running copy checks for paths sent by a later launch.
const INCOMING_INTERVAL: Duration = Duration::from_millis(150);

fn main() {
    // A file given on the command line is opened by this copy, or handed to the
    // copy already running. A copy that only hands the file over exits before
    // it makes a window.
    let file = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|path| path.is_file());
    if let Some(path) = &file
        && handoff::send(path)
    {
        return;
    }

    Application::new()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            theme::init(cx);
            theme::watch(cx);
            media::init(cx);
            media::init_music(cx);
            progress::init(cx);
            streams::init(cx);
            player::layout::init(cx);
            playlists::init(cx);
            if let Err(reason) = engine::init(cx) {
                logfile::error(format_args!(
                    "{APP_NAME}: playback is unavailable: {reason}"
                ));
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
            if let Some(receiver) = handoff::listen() {
                open_handed_over(cx, receiver);
            }
            if let Some(path) = &file {
                open_file(cx, path);
            }
            cx.activate(true);
        });
}

/// Plays a file this copy was started with.
fn open_file(cx: &mut App, path: &Path) {
    if let Err(reason) = engine::open(cx, path) {
        logfile::error(format_args!(
            "{APP_NAME}: could not open {}: {reason}",
            path.display()
        ));
    }
}

/// Plays files that later launches hand over to this copy. The latest one wins.
fn open_handed_over(cx: &mut App, receiver: Receiver<PathBuf>) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        loop {
            cx.background_executor().timer(INCOMING_INTERVAL).await;
            let latest = receiver.try_iter().last();
            if let Some(path) = latest {
                let opened = cx.update(|cx| {
                    cx.activate(true);
                    open_file(cx, &path);
                });
                if opened.is_err() {
                    break;
                }
            }
        }
    })
    .detach();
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
