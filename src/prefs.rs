//! The app's settings, saved as TOML in the app data folder. The file's presence
//! marks the first-run setup as finished, so it only opens once. Any setting
//! missing from the file takes its default.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
    media,
    options::{Options, options_are_default},
    theme::config::{Accents, Colors, Font, Shapes, Sizes, Typography, is_default},
};

/// The saved settings.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// 0 Light, 1 Dark, 2 System.
    pub theme: usize,
    /// An index into the accent swatches.
    pub accent: usize,
    /// The folder whose videos fill the Videos place.
    pub media_folder: PathBuf,
    /// The folder whose songs fill the Music place.
    pub music_folder: PathBuf,
    /// Where snapshots are saved.
    pub snapshot_folder: PathBuf,
    /// The controls in the bottom bar.
    pub player_layout: crate::player::layout::Layout,
    /// Whether the window takes the size of the video when one starts.
    pub resize_to_video: bool,
    /// Colour overrides. Only the colours set here differ from the built-in ones.
    #[serde(skip_serializing_if = "is_default")]
    pub colors: Colors,
    /// The accent swatches.
    #[serde(skip_serializing_if = "is_default")]
    pub accents: Accents,
    /// The sizes of the bars, panels and windows.
    #[serde(skip_serializing_if = "is_default")]
    pub sizes: Sizes,
    /// The corner radii of the surfaces.
    #[serde(skip_serializing_if = "is_default")]
    pub shapes: Shapes,
    /// The text size.
    #[serde(skip_serializing_if = "is_default")]
    pub typography: Typography,
    /// Whether a file picks up where it was left off.
    #[serde(skip_serializing_if = "is_true")]
    pub resume_playback: bool,
    /// Whether the window title shows the name of the file playing.
    #[serde(skip_serializing_if = "is_true")]
    pub file_name_in_title: bool,
    /// Whether the window reopens where and how big it was last closed.
    #[serde(skip_serializing_if = "is_true")]
    pub remember_window: bool,
    /// Whether the screen stays on while a video plays.
    #[serde(skip_serializing_if = "is_true")]
    pub stop_screensaver: bool,
    /// Whether each video starts in fullscreen.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub start_fullscreen: bool,
    /// Whether snapshots are numbered in order rather than named by time.
    #[serde(skip_serializing_if = "is_true")]
    pub number_snapshots: bool,
    /// Whether a snapshot opens in a preview window once it is taken.
    #[serde(skip_serializing_if = "is_true")]
    pub preview_snapshots: bool,
    /// The text a snapshot's file name starts with, before the number or time.
    pub snapshot_prefix: String,
    /// The width snapshots are saved at, in pixels. Zero keeps the video's own size.
    pub snapshot_width: u32,
    /// Whether the top bar and controls show in fullscreen. When off they stay hidden there.
    #[serde(skip_serializing_if = "is_true")]
    pub show_controls_fullscreen: bool,
    /// Text a file's path can contain to keep its progress from being remembered. Empty means none.
    pub never_remember: String,
    /// Whether the recently played videos are listed under Continue Watching.
    #[serde(skip_serializing_if = "is_true")]
    pub save_recent: bool,
    /// Whether messages are written to the log file in the app folder.
    #[serde(skip_serializing_if = "is_true")]
    pub save_log: bool,
    /// What the log file keeps: "Errors only" or "Everything".
    pub log_detail: String,
    /// Whether the windows stay above other windows.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_above: bool,
    /// When the controls hide while the pointer is still: "Never", "In fullscreen only" or "Always".
    pub hide_controls: String,
    /// How long the pointer must be still before the controls hide, in seconds.
    pub hide_after_seconds: u32,
    /// How much the Up and Down keys change the volume, in percent.
    pub volume_step: u32,
    /// The loudest the volume can be set, in percent: 100, 200 or 300.
    pub max_volume: u32,
    /// The image format snapshots are saved in: "PNG" or "JPEG".
    #[serde(skip_serializing_if = "is_default")]
    pub snapshot_format: String,
    /// The window's place and size when it was last closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_bounds: Option<SavedBounds>,
    /// Options the playback engine starts with, such as subtitles.
    #[serde(skip_serializing_if = "options_are_default")]
    pub options: Options,
    /// Whether confirmation and error dialogs are shown.
    #[serde(skip_serializing_if = "is_default")]
    pub show_dialogs: bool,
    /// Whether the videos in a folder's subfolders are included in the folder's list.
    #[serde(skip_serializing_if = "is_true")]
    pub include_subfolders: bool,
    /// Whether the next file after one ends is picked at random from the folder.
    #[serde(skip_serializing_if = "is_default")]
    pub shuffle: bool,
    /// What happens after a file ends: 0 Off, 1 One (the same file again), 2 All (back to the start of the folder).
    #[serde(skip_serializing_if = "is_default")]
    pub repeat: u8,
    /// Whether playback stops at the end of each file instead of moving on.
    #[serde(skip_serializing_if = "is_default")]
    pub stop_after_each: bool,
    /// The playback speed a file starts at: 1.0 is normal.
    #[serde(skip_serializing_if = "is_default")]
    pub default_rate: f32,
    /// Whether a file starts playing as soon as it opens.
    #[serde(skip_serializing_if = "is_true")]
    pub start_playing: bool,
    /// How far the arrow keys skip, in seconds.
    #[serde(skip_serializing_if = "is_default")]
    pub short_skip_seconds: u32,
    /// How far Shift with an arrow key skips, in seconds.
    pub very_short_skip_seconds: u32,
    /// How far Ctrl with an arrow key skips, in seconds.
    pub medium_skip_seconds: u32,
    /// How far Ctrl and Shift with an arrow key skip, in seconds.
    pub long_skip_seconds: u32,
    /// Whether the file lists show hidden files and folders.
    #[serde(skip_serializing_if = "is_default")]
    pub show_hidden: bool,
    /// The font for all text.
    #[serde(skip_serializing_if = "is_default")]
    pub font: Font,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: 1,
            accent: 0,
            media_folder: media::default_folder(),
            music_folder: media::default_music_folder(),
            snapshot_folder: default_snapshot_folder(),
            player_layout: Default::default(),
            resize_to_video: true,
            colors: Colors::default(),
            accents: Accents::default(),
            sizes: Sizes::default(),
            shapes: Shapes::default(),
            typography: Typography::default(),
            options: Options::default(),
            show_dialogs: false,
            include_subfolders: true,
            shuffle: false,
            repeat: 0,
            stop_after_each: false,
            resume_playback: true,
            file_name_in_title: true,
            remember_window: true,
            stop_screensaver: true,
            start_fullscreen: false,
            number_snapshots: true,
            preview_snapshots: true,
            snapshot_format: "PNG".into(),
            snapshot_prefix: "snapshot".into(),
            snapshot_width: 0,
            save_recent: true,
            never_remember: String::new(),
            show_controls_fullscreen: true,
            save_log: true,
            log_detail: "Errors only".into(),
            keep_above: false,
            hide_controls: "Never".into(),
            hide_after_seconds: 3,
            volume_step: 5,
            max_volume: 200,
            window_bounds: None,
            default_rate: 1.0,
            start_playing: true,
            short_skip_seconds: SHORT_SKIP_SECONDS,
            very_short_skip_seconds: 3,
            medium_skip_seconds: 60,
            long_skip_seconds: 300,
            show_hidden: false,
            font: Font::default(),
        }
    }
}

/// Whether confirmation and error dialogs are shown. Off unless turned on.
pub fn show_dialogs() -> bool {
    load().is_some_and(|saved| saved.show_dialogs)
}

/// Changes the saved settings with `change`, and saves them.
pub fn update(change: impl FnOnce(&mut Prefs)) {
    let mut saved = load().unwrap_or_default();
    change(&mut saved);
    save(saved);
}

/// Saves whether confirmation and error dialogs are shown.
pub fn set_show_dialogs(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.show_dialogs = on;
    save(saved);
}

/// Whether the videos in subfolders are included in a folder's list. On unless turned off.
pub fn include_subfolders() -> bool {
    load().is_none_or(|saved| saved.include_subfolders)
}

/// Saves whether the videos in subfolders are included in a folder's list.
pub fn set_include_subfolders(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.include_subfolders = on;
    save(saved);
}

/// Whether the next file is picked at random. Off unless turned on.
pub fn shuffle() -> bool {
    load().is_some_and(|saved| saved.shuffle)
}

/// Saves whether the next file is picked at random.
pub fn set_shuffle(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.shuffle = on;
    save(saved);
}

/// What happens after a file ends: 0 Off, 1 One, 2 All.
pub fn repeat() -> u8 {
    load().map_or(0, |saved| saved.repeat)
}

/// Saves what happens after a file ends.
pub fn set_repeat(mode: u8) {
    let mut saved = load().unwrap_or_default();
    saved.repeat = mode;
    save(saved);
}

/// Whether playback stops at the end of each file.
pub fn stop_after_each() -> bool {
    load().is_some_and(|saved| saved.stop_after_each)
}

/// Saves whether playback stops at the end of each file.
pub fn set_stop_after_each(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.stop_after_each = on;
    save(saved);
}

/// Whether a file picks up where it was left off. On unless turned off.
pub fn resume_playback() -> bool {
    load().is_none_or(|saved| saved.resume_playback)
}

/// A window's place and size, in pixels.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SavedBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Whether each video starts in fullscreen.
pub fn start_fullscreen() -> bool {
    load().is_some_and(|saved| saved.start_fullscreen)
}

/// Saves whether each video starts in fullscreen.
pub fn set_start_fullscreen(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.start_fullscreen = on;
    save(saved);
}

/// Whether the windows stay above other windows. Off unless turned on.
pub fn keep_above() -> bool {
    load().is_some_and(|saved| saved.keep_above)
}

/// Saves whether the windows stay above other windows.
pub fn set_keep_above(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.keep_above = on;
    save(saved);
}

/// When the controls hide while the pointer is still: "Never" unless changed.
pub fn hide_controls() -> String {
    load().map_or_else(|| "Never".into(), |saved| saved.hide_controls)
}

/// Saves when the controls hide while the pointer is still.
pub fn set_hide_controls(choice: &str) {
    let mut saved = load().unwrap_or_default();
    saved.hide_controls = choice.to_string();
    save(saved);
}

/// How much the Up and Down keys change the volume. 5 unless changed.
pub fn volume_step() -> u32 {
    load().map_or(5, |saved| saved.volume_step)
}

/// Saves how much the Up and Down keys change the volume. Kept between 1 and 20.
pub fn set_volume_step(step: u32) {
    let mut saved = load().unwrap_or_default();
    saved.volume_step = step.clamp(1, 20);
    save(saved);
}

/// The loudest the volume can be set, in percent. 200 unless changed.
pub fn max_volume() -> i32 {
    load().map_or(200, |saved| saved.max_volume) as i32
}

/// Saves the loudest the volume can be set, in percent: 100, 200 or 300.
pub fn set_max_volume(percent: u32) {
    let mut saved = load().unwrap_or_default();
    saved.max_volume = percent.clamp(100, 300);
    save(saved);
}

/// How long the pointer must be still before the controls hide.
pub fn hide_after() -> std::time::Duration {
    let seconds = load().map_or(3, |saved| saved.hide_after_seconds);
    std::time::Duration::from_secs(seconds as u64)
}

/// Saves how long the pointer must be still before the controls hide.
pub fn set_hide_after(seconds: u32) {
    let mut saved = load().unwrap_or_default();
    saved.hide_after_seconds = seconds;
    save(saved);
}

/// Whether the screen stays on while a video plays.
pub fn stop_screensaver() -> bool {
    load().is_none_or(|saved| saved.stop_screensaver)
}

/// Saves whether the screen stays on while a video plays.
pub fn set_stop_screensaver(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.stop_screensaver = on;
    save(saved);
}

/// Whether the window reopens where and how big it was last closed.
pub fn remember_window() -> bool {
    load().is_none_or(|saved| saved.remember_window)
}

/// Saves whether the window reopens where and how big it was last closed.
pub fn set_remember_window(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.remember_window = on;
    save(saved);
}

/// Where the window was last closed, if it was saved.
pub fn window_bounds() -> Option<SavedBounds> {
    load().and_then(|saved| saved.window_bounds)
}

/// Saves where the window is, for the next time it opens.
pub fn save_window_bounds(bounds: SavedBounds) {
    let mut saved = load().unwrap_or_default();
    saved.window_bounds = Some(bounds);
    save(saved);
}

/// Whether the window title shows the name of the file playing.
pub fn file_name_in_title() -> bool {
    load().is_none_or(|saved| saved.file_name_in_title)
}

/// Saves whether the window title shows the name of the file playing.
pub fn set_file_name_in_title(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.file_name_in_title = on;
    save(saved);
}

/// Saves whether a file picks up where it was left off.
pub fn set_resume_playback(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.resume_playback = on;
    save(saved);
}

/// The playback speed a file starts at.
pub fn default_rate() -> f32 {
    load().map_or(1.0, |saved| saved.default_rate)
}

/// Saves the playback speed a file starts at.
pub fn set_default_rate(rate: f32) {
    let mut saved = load().unwrap_or_default();
    saved.default_rate = rate;
    save(saved);
}

/// Whether a file starts playing when it opens. On unless turned off.
pub fn start_playing() -> bool {
    load().is_none_or(|saved| saved.start_playing)
}

/// Saves whether a file starts playing when it opens.
pub fn set_start_playing(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.start_playing = on;
    save(saved);
}

fn is_true(value: &bool) -> bool {
    *value
}

/// The default skip of the arrow keys, in seconds.
pub const SHORT_SKIP_SECONDS: u32 = 10;

/// How far the arrow keys skip, in milliseconds.
pub fn short_skip_millis() -> i64 {
    load().map_or(SHORT_SKIP_SECONDS, |saved| saved.short_skip_seconds) as i64 * 1000
}

/// How far an arrow key skips with a modifier, in milliseconds: very short with
/// Shift, medium with Ctrl, long with Ctrl and Shift.
#[derive(Clone, Copy)]
pub enum SkipLength {
    VeryShort,
    Medium,
    Long,
}

impl SkipLength {
    /// The skip an arrow key makes with these modifiers. `None` without Ctrl or
    /// Shift, which is the short skip.
    pub fn from_modifiers(control: bool, shift: bool) -> Option<Self> {
        match (control, shift) {
            (true, true) => Some(SkipLength::Long),
            (true, false) => Some(SkipLength::Medium),
            (false, true) => Some(SkipLength::VeryShort),
            (false, false) => None,
        }
    }
}

/// The skip for a modifier-and-arrow key, in milliseconds.
pub fn skip_millis(length: SkipLength) -> i64 {
    load().unwrap_or_default().skip_seconds(length) as i64 * 1000
}

/// Saves how far a modifier-and-arrow key skips, in seconds. Kept between 1 and 3600.
pub fn set_skip(length: SkipLength, seconds: u32) {
    let mut saved = load().unwrap_or_default();
    let seconds = seconds.clamp(1, 3600);
    match length {
        SkipLength::VeryShort => saved.very_short_skip_seconds = seconds,
        SkipLength::Medium => saved.medium_skip_seconds = seconds,
        SkipLength::Long => saved.long_skip_seconds = seconds,
    }
    save(saved);
}

impl Prefs {
    fn skip_seconds(&self, length: SkipLength) -> u32 {
        match length {
            SkipLength::VeryShort => self.very_short_skip_seconds,
            SkipLength::Medium => self.medium_skip_seconds,
            SkipLength::Long => self.long_skip_seconds,
        }
    }
}

/// The app's folder for its settings and saved data. Windows keeps it in
/// %APPDATA%. Elsewhere it follows the XDG config folder, which is ~/.config
/// unless XDG_CONFIG_HOME is set.
pub fn app_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        let appdata = std::env::var_os("APPDATA")?;
        return Some(PathBuf::from(appdata).join(env!("CARGO_PKG_NAME")));
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config.join(env!("CARGO_PKG_NAME")))
}

/// The file the settings are saved in.
pub fn path() -> Option<PathBuf> {
    Some(app_dir()?.join("settings.toml"))
}

/// The saved settings, or `None` if the setup has not been finished.
pub fn load() -> Option<Prefs> {
    let text = std::fs::read_to_string(path()?).ok()?;
    toml::from_str(&text).ok()
}

/// The Pictures folder's sub-folder for snapshots, used until another is chosen.
fn default_snapshot_folder() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join("Pictures").join(env!("APP_NAME"))
}

/// Whether snapshots are numbered in order rather than named by time.
pub fn number_snapshots() -> bool {
    load().is_none_or(|saved| saved.number_snapshots)
}

/// Saves whether snapshots are numbered in order.
pub fn set_number_snapshots(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.number_snapshots = on;
    save(saved);
}

/// Whether a snapshot opens in a preview window once it is taken.
pub fn preview_snapshots() -> bool {
    load().is_none_or(|saved| saved.preview_snapshots)
}

/// Saves whether a snapshot opens in a preview window.
pub fn set_preview_snapshots(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.preview_snapshots = on;
    save(saved);
}

/// The text a snapshot's file name starts with. "snapshot" unless changed.
pub fn snapshot_prefix() -> String {
    load().map_or_else(|| "snapshot".into(), |saved| saved.snapshot_prefix)
}

/// Saves the text a snapshot's file name starts with. An empty prefix is saved
/// as "snapshot", so the file names stay usable.
pub fn set_snapshot_prefix(prefix: &str) {
    let mut saved = load().unwrap_or_default();
    saved.snapshot_prefix = if prefix.is_empty() {
        "snapshot".into()
    } else {
        prefix.to_string()
    };
    save(saved);
}

/// Whether the top bar and controls show in fullscreen. On unless turned off.
pub fn show_controls_fullscreen() -> bool {
    load().is_none_or(|saved| saved.show_controls_fullscreen)
}

/// Saves whether the top bar and controls show in fullscreen.
pub fn set_show_controls_fullscreen(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.show_controls_fullscreen = on;
    save(saved);
}

/// The text that keeps a file's progress from being remembered. Empty unless set.
pub fn never_remember() -> String {
    load().map_or_else(String::new, |saved| saved.never_remember)
}

/// Saves the text that keeps a file's progress from being remembered.
pub fn set_never_remember(text: &str) {
    let mut saved = load().unwrap_or_default();
    saved.never_remember = text.trim().to_string();
    save(saved);
}

/// Whether recently played videos are listed under Continue Watching. On unless turned off.
pub fn save_recent() -> bool {
    load().is_none_or(|saved| saved.save_recent)
}

/// Saves whether recently played videos are listed under Continue Watching.
pub fn set_save_recent(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.save_recent = on;
    save(saved);
}

/// Whether messages are written to the log file. On unless turned off.
pub fn save_log() -> bool {
    load().is_none_or(|saved| saved.save_log)
}

/// Saves whether messages are written to the log file.
pub fn set_save_log(on: bool) {
    let mut saved = load().unwrap_or_default();
    saved.save_log = on;
    save(saved);
}

/// What the log file keeps: "Errors only" unless changed.
pub fn log_detail() -> String {
    load().map_or_else(|| "Errors only".into(), |saved| saved.log_detail)
}

/// Saves what the log file keeps.
pub fn set_log_detail(detail: &str) {
    let mut saved = load().unwrap_or_default();
    saved.log_detail = detail.to_string();
    save(saved);
}

/// The width snapshots are saved at, in pixels. Zero keeps the video's own size.
pub fn snapshot_width() -> u32 {
    load().map_or(0, |saved| saved.snapshot_width)
}

/// Saves the width snapshots are saved at. Zero keeps the video's own size.
pub fn set_snapshot_width(width: u32) {
    let mut saved = load().unwrap_or_default();
    saved.snapshot_width = width;
    save(saved);
}

/// The file extension snapshots are saved with, which sets their format.
/// PNG unless JPEG is chosen.
pub fn snapshot_extension() -> &'static str {
    match load().map(|saved| saved.snapshot_format).as_deref() {
        Some("JPEG") => "jpg",
        _ => "png",
    }
}

/// Saves the image format snapshots are saved in: "PNG" or "JPEG".
pub fn set_snapshot_format(format: &str) {
    let mut saved = load().unwrap_or_default();
    saved.snapshot_format = format.to_string();
    save(saved);
}

/// The folder snapshots are saved to.
pub fn snapshot_folder() -> PathBuf {
    load()
        .map(|saved| saved.snapshot_folder)
        .unwrap_or_else(default_snapshot_folder)
}

/// Changes the snapshot folder and saves it.
pub fn set_snapshot_folder(folder: PathBuf) {
    let mut saved = load().unwrap_or_default();
    saved.snapshot_folder = folder;
    save(saved);
}

/// Saves the bottom bar layout.
pub fn set_player_layout(layout: crate::player::layout::Layout) {
    let mut saved = load().unwrap_or_default();
    saved.player_layout = layout;
    save(saved);
}

/// Saves the theme choice: 0 Light, 1 Dark, 2 System.
pub fn set_theme(choice: usize) {
    let mut saved = load().unwrap_or_default();
    saved.theme = choice;
    save(saved);
}

/// Saves the accent swatch index.
pub fn set_accent(index: usize) {
    let mut saved = load().unwrap_or_default();
    saved.accent = index;
    save(saved);
}

/// Saves how far the arrow keys skip, in seconds. Kept between 1 and 600.
pub fn set_short_skip(seconds: u32) {
    let mut saved = load().unwrap_or_default();
    saved.short_skip_seconds = seconds.clamp(1, 600);
    save(saved);
}

/// Saves whether the file lists show hidden files and folders.
pub fn set_show_hidden(show: bool) {
    let mut saved = load().unwrap_or_default();
    saved.show_hidden = show;
    save(saved);
}

/// Saves whether the window resizes to fit a video.
pub fn set_resize_to_video(resize: bool) {
    let mut saved = load().unwrap_or_default();
    saved.resize_to_video = resize;
    save(saved);
}

/// Changes the music folder and saves it.
pub fn set_music_folder(folder: PathBuf) {
    let mut saved = load().unwrap_or_default();
    saved.music_folder = folder;
    save(saved);
}

/// Saves the settings, and marks the setup as finished.
pub fn save(prefs: Prefs) {
    let Some(path) = path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = toml::to_string_pretty(&prefs) {
        let _ = std::fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_pick_the_skip_length() {
        assert!(SkipLength::from_modifiers(false, false).is_none());
        assert!(matches!(
            SkipLength::from_modifiers(false, true),
            Some(SkipLength::VeryShort)
        ));
        assert!(matches!(
            SkipLength::from_modifiers(true, false),
            Some(SkipLength::Medium)
        ));
        assert!(matches!(
            SkipLength::from_modifiers(true, true),
            Some(SkipLength::Long)
        ));
    }

    #[test]
    fn defaults_survive_a_round_trip_through_the_file() {
        let text = toml::to_string_pretty(&Prefs::default()).unwrap();
        let back: Prefs = toml::from_str(&text).unwrap();
        assert_eq!(back.snapshot_prefix, "snapshot");
        assert_eq!(back.snapshot_format, "PNG");
        assert_eq!(back.snapshot_width, 0);
        assert_eq!(back.max_volume, 200);
        assert_eq!(back.volume_step, 5);
        assert_eq!(back.hide_controls, "Never");
        assert_eq!(back.hide_after_seconds, 3);
        assert_eq!(back.log_detail, "Errors only");
        assert!(back.save_log && back.save_recent && back.show_controls_fullscreen);
        assert!(!back.keep_above);
        assert_eq!(back.very_short_skip_seconds, 3);
        assert_eq!(back.medium_skip_seconds, 60);
        assert_eq!(back.long_skip_seconds, 300);
        assert_eq!(back.options.http_proxy, "");
        assert!(back.options.seek_precisely);
    }

    #[test]
    fn a_file_from_before_these_settings_loads_with_their_defaults() {
        // Only a few settings, as an older version wrote them.
        let old: Prefs = toml::from_str("theme = 1\nshort_skip_seconds = 15\n").unwrap();
        assert_eq!(old.short_skip_seconds, 15);
        assert_eq!(old.snapshot_prefix, "snapshot");
        assert_eq!(old.max_volume, 200);
        assert_eq!(old.hide_after_seconds, 3);
        assert_eq!(old.log_detail, "Errors only");
        assert!(old.save_log && old.save_recent && old.show_controls_fullscreen);
        assert!(old.options.seek_precisely);
    }
}
