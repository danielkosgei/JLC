//! The media folder chosen in the first-run setup. Its contents fill the
//! Videos place, so the library shows the user's own files.

use std::{
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use gpui::{App, Global};

use crate::prefs;

/// File extensions shown in the library. Folders are always shown.
const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "webm", "m4v", "wmv", "flv", "mpg", "mpeg", "ts",
];

/// File extensions shown in the music library.
const AUDIO_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "ogg", "m4a", "aac", "opus", "wma"];

/// A folder or video file directly inside the media folder.
#[derive(Clone)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    /// Seconds since the Unix epoch when it was last changed.
    pub modified: u64,
}

/// How the media folder's videos are ordered. Folders always come first.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Order {
    #[default]
    TitleAscending,
    TitleDescending,
    NewestFirst,
    OldestFirst,
    UnwatchedFirst,
    WatchedFirst,
}

/// What the media folder holds, read when the folder is set.
pub struct MediaLibrary {
    pub folder: PathBuf,
    pub entries: Vec<Entry>,
}

impl Global for MediaLibrary {}

/// The user's Videos folder, used until another one is chosen.
pub fn default_folder() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join("Videos")
}

/// Changes the media folder from the menu, and saves it in the prefs.
pub fn choose_folder(cx: &mut App, folder: PathBuf) {
    let mut saved = prefs::load().unwrap_or_default();
    saved.media_folder = folder.clone();
    prefs::save(saved);
    set_folder(cx, folder);
}

/// Loads the saved media folder when the app starts.
pub fn init(cx: &mut App) {
    let folder = prefs::load()
        .map(|saved| saved.media_folder)
        .unwrap_or_else(default_folder);
    set_folder(cx, folder);
}

/// Sets the media folder and reads its contents.
pub fn set_folder(cx: &mut App, folder: PathBuf) {
    let entries = scan(&folder);
    cx.set_global(MediaLibrary { folder, entries });
}

/// The videos to move between, in the order the file list shows them. With
/// "Include subfolders" on, the videos in the subfolders are included too, each
/// subfolder's after the videos of the folder above it.
pub fn videos(cx: &App) -> Vec<PathBuf> {
    let library = library(cx);
    if !prefs::include_subfolders() {
        return library
            .entries
            .iter()
            .filter(|entry| !entry.is_dir)
            .map(|entry| entry.path.clone())
            .collect();
    }
    let mut found = Vec::new();
    collect_videos(&library.folder, &mut found);
    found
}

fn collect_videos(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in scan(folder) {
        if entry.is_dir {
            collect_videos(&entry.path, found);
        } else {
            found.push(entry.path);
        }
    }
}

pub fn library(cx: &App) -> &MediaLibrary {
    cx.global::<MediaLibrary>()
}

/// The full path of a video in the media folder, by its file name.
pub fn file_path(cx: &App, name: &str) -> Option<PathBuf> {
    library(cx)
        .entries
        .iter()
        .find(|entry| !entry.is_dir && entry.name == name)
        .map(|entry| entry.path.clone())
}

/// Folders first, then video files, each sorted by name.
pub fn scan(folder: &Path) -> Vec<Entry> {
    scan_with(folder, VIDEO_EXTENSIONS)
}

/// Lists the folders and the files with one of `extensions` in `folder`.
fn scan_with(folder: &Path, extensions: &[&str]) -> Vec<Entry> {
    let Ok(read) = std::fs::read_dir(folder) else {
        return Vec::new();
    };

    let show_hidden = crate::prefs::load().is_some_and(|saved| saved.show_hidden);
    let mut entries: Vec<Entry> = read
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let metadata = entry.metadata().ok();
            if !show_hidden && is_hidden(&entry.file_name(), metadata.as_ref()) {
                return None;
            }
            let is_dir = path.is_dir();
            let is_video = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| extensions.contains(&ext.to_lowercase().as_str()));
            let modified = metadata
                .as_ref()
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |elapsed| elapsed.as_secs());
            (is_dir || is_video).then(|| Entry {
                name: entry.file_name().to_string_lossy().into_owned(),
                path,
                is_dir,
                modified,
            })
        })
        .collect();

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

/// Whether an entry is hidden: a dot name, or the hidden attribute on Windows.
fn is_hidden(name: &std::ffi::OsStr, metadata: Option<&std::fs::Metadata>) -> bool {
    if name.to_string_lossy().starts_with('.') {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const HIDDEN: u32 = 0x2;
        if metadata.is_some_and(|metadata| metadata.file_attributes() & HIDDEN != 0) {
            return true;
        }
    }
    let _ = metadata;
    false
}

/// Whether a path is a song, which is not tracked for progress.
pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| AUDIO_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
}

/// The music library: the songs in its folder, which the user can change.
pub struct MusicLibrary {
    entries: Vec<Entry>,
}

impl Global for MusicLibrary {}

/// The user's Music folder, used until another one is chosen.
pub fn default_music_folder() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join("Music")
}

/// Loads the music library from the saved folder, or the default one.
pub fn init_music(cx: &mut App) {
    let folder = crate::prefs::load()
        .map(|saved| saved.music_folder)
        .unwrap_or_else(default_music_folder);
    let entries = scan_music(&folder);
    cx.set_global(MusicLibrary { entries });
}

/// The songs in the music folder, in the order the library lists them.
pub fn music(cx: &App) -> &[Entry] {
    match cx.try_global::<MusicLibrary>() {
        Some(library) => &library.entries,
        None => &[],
    }
}

/// Changes the music folder, saves the choice, and reads the new folder.
pub fn set_music_folder(cx: &mut App, folder: PathBuf) {
    crate::prefs::set_music_folder(folder.clone());
    let entries = scan_music(&folder);
    cx.set_global(MusicLibrary { entries });
    cx.refresh_windows();
}

/// The songs directly in `folder`. Folders are left out for now.
fn scan_music(folder: &Path) -> Vec<Entry> {
    scan_with(folder, AUDIO_EXTENSIONS)
        .into_iter()
        .filter(|entry| !entry.is_dir)
        .collect()
}
