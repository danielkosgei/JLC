//! The network streams added in the Open Network Stream dialog. They are kept
//! in the app data folder, one address per line.

use std::path::PathBuf;

use gpui::{App, Global};

#[derive(Default)]
pub struct Streams {
    urls: Vec<String>,
}

impl Global for Streams {}

fn file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join(env!("CARGO_PKG_NAME")).join("streams"))
}

/// Loads the saved streams.
pub fn init(cx: &mut App) {
    let urls = file()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| {
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    cx.set_global(Streams { urls });
}

/// The saved stream addresses, in the order they were added.
pub fn list(cx: &App) -> Vec<String> {
    cx.try_global::<Streams>()
        .map(|streams| streams.urls.clone())
        .unwrap_or_default()
}

/// Saves a stream address. An address that is already saved is not added twice.
pub fn add(cx: &mut App, url: String) {
    let mut urls = list(cx);
    if urls.contains(&url) {
        return;
    }
    urls.push(url);

    if let Some(path) = file() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let text: String = urls.iter().map(|url| format!("{url}\n")).collect();
        let _ = std::fs::write(path, text);
    }
    cx.set_global(Streams { urls });
    cx.refresh_windows();
}
