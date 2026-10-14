//! Playlists the user creates. Each has a name and the addresses of its items:
//! file paths, or stream addresses. They are kept in the app data folder, as a
//! `playlist<TAB>name` line followed by one `item<TAB>address` line per item.

use std::path::PathBuf;

use gpui::{App, Global};

#[derive(Clone)]
pub struct Playlist {
    pub name: String,
    pub items: Vec<String>,
}

#[derive(Default)]
pub struct Playlists {
    lists: Vec<Playlist>,
}

impl Global for Playlists {}

fn file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join(env!("CARGO_PKG_NAME")).join("playlists"))
}

/// Loads the saved playlists. Lines that don't parse are skipped.
pub fn init(cx: &mut App) {
    let mut lists: Vec<Playlist> = Vec::new();
    if let Some(text) = file().and_then(|path| std::fs::read_to_string(path).ok()) {
        for line in text.lines() {
            match line.split_once('\t') {
                Some(("playlist", name)) => lists.push(Playlist {
                    name: name.to_owned(),
                    items: Vec::new(),
                }),
                Some(("item", address)) => {
                    if let Some(list) = lists.last_mut() {
                        list.items.push(address.to_owned());
                    }
                }
                _ => {}
            }
        }
    }
    cx.set_global(Playlists { lists });
}

/// Every saved playlist, in the order they were created.
pub fn list(cx: &App) -> Vec<Playlist> {
    cx.try_global::<Playlists>()
        .map(|playlists| playlists.lists.clone())
        .unwrap_or_default()
}

/// The items of the playlist called `name`, in order.
pub fn items(cx: &App, name: &str) -> Vec<String> {
    list(cx)
        .into_iter()
        .find(|playlist| playlist.name == name)
        .map(|playlist| playlist.items)
        .unwrap_or_default()
}

/// Creates an empty playlist and saves it. A name that is already used does nothing.
pub fn create(cx: &mut App, name: String) {
    let mut lists = list(cx);
    if lists.iter().any(|playlist| playlist.name == name) {
        return;
    }
    lists.push(Playlist {
        name,
        items: Vec::new(),
    });

    if let Some(path) = file() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut text = String::new();
        for playlist in &lists {
            text.push_str(&format!("playlist\t{}\n", playlist.name));
            for item in &playlist.items {
                text.push_str(&format!("item\t{item}\n"));
            }
        }
        let _ = std::fs::write(path, text);
    }
    cx.set_global(Playlists { lists });
    cx.refresh_windows();
}
