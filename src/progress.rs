//! Where each video was left: its position, its length, and when it was last
//! played. It lets a video resume, shows how far through it the user got, and
//! fills Continue Watching.
//!
//! Stored as one line per video in the app's data folder, so it survives
//! restarts: `updated<TAB>time<TAB>length<TAB>path`, all in milliseconds except
//! `updated`, which is seconds since the Unix epoch.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use gpui::{App, Global};

/// A video counts as watched from this fraction of its length.
pub const WATCHED_FRACTION: f32 = 0.95;

#[derive(Clone, Copy)]
pub struct Mark {
    /// Milliseconds into the video when it was left.
    pub time: i64,
    /// Milliseconds.
    pub length: i64,
    /// Seconds since the Unix epoch when it was last played.
    pub updated: u64,
}

impl Mark {
    /// How far through the video, from 0.0 to 1.0.
    pub fn fraction(&self) -> f32 {
        if self.length <= 0 {
            return 0.0;
        }
        (self.time as f32 / self.length as f32).clamp(0.0, 1.0)
    }

    pub fn watched(&self) -> bool {
        self.fraction() >= WATCHED_FRACTION
    }
}

#[derive(Default)]
pub struct Progress {
    marks: HashMap<PathBuf, Mark>,
}

impl Global for Progress {}

fn file() -> Option<PathBuf> {
    Some(crate::prefs::app_dir()?.join("progress"))
}

/// Loads the saved progress. Lines that don't parse are skipped.
pub fn init(cx: &mut App) {
    let mut marks = HashMap::new();
    if let Some(text) = file().and_then(|path| std::fs::read_to_string(path).ok()) {
        for line in text.lines() {
            let mut fields = line.splitn(4, '\t');
            let (Some(updated), Some(time), Some(length), Some(path)) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if let (Ok(updated), Ok(time), Ok(length)) =
                (updated.parse(), time.parse(), length.parse())
            {
                marks.insert(
                    PathBuf::from(path),
                    Mark {
                        time,
                        length,
                        updated,
                    },
                );
            }
        }
    }
    cx.set_global(Progress { marks });
}

/// The saved mark for a video, if it has one.
pub fn get(cx: &App, path: &Path) -> Option<Mark> {
    cx.try_global::<Progress>()?.marks.get(path).copied()
}

/// Every video with a mark, most recently played first. Empty while Save recently
/// played items is off; the marks themselves are kept, so resuming still works.
pub fn recent(cx: &App) -> Vec<(PathBuf, Mark)> {
    if !crate::prefs::save_recent() {
        return Vec::new();
    }
    let Some(progress) = cx.try_global::<Progress>() else {
        return Vec::new();
    };
    let mut marks: Vec<(PathBuf, Mark)> = progress
        .marks
        .iter()
        .map(|(path, mark)| (path.clone(), *mark))
        .collect();
    marks.sort_by_key(|entry| std::cmp::Reverse(entry.1.updated));
    marks
}

/// Forgets every video's progress, and saves the empty file.
pub fn clear(cx: &mut App) {
    if let Some(file) = file() {
        let _ = std::fs::write(file, "");
    }
    cx.set_global(Progress::default());
}

/// Whether a path matches the Never remember text, ignoring case. An empty text
/// matches nothing.
pub fn never_remembered(path: &Path, text: &str) -> bool {
    let text = text.to_lowercase();
    !text.is_empty() && path.to_string_lossy().to_lowercase().contains(&text)
}

/// Records where a video was left, and saves the file. A path that contains the
/// Never remember text is not recorded.
pub fn set(cx: &mut App, path: &Path, time: i64, length: i64) {
    if never_remembered(path, &crate::prefs::never_remember()) {
        return;
    }
    let updated = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let Some(progress) = cx.try_global::<Progress>() else {
        return;
    };
    let mut marks = progress.marks.clone();
    marks.insert(
        path.to_owned(),
        Mark {
            time,
            length,
            updated,
        },
    );

    let text: String = marks
        .iter()
        .map(|(path, mark)| {
            format!(
                "{}\t{}\t{}\t{}\n",
                mark.updated,
                mark.time,
                mark.length,
                path.display()
            )
        })
        .collect();
    if let Some(file) = file() {
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, text);
    }
    cx.set_global(Progress { marks });
}

#[cfg(test)]
mod tests {
    use super::never_remembered;
    use std::path::Path;

    #[test]
    fn never_remember_text_matches_any_part_of_a_path_ignoring_case() {
        let episode = Path::new(r"F:\Series\Eyes of Wakanda - Season 1\E01.mkv");
        assert!(never_remembered(episode, "wakanda"));
        assert!(never_remembered(episode, "SEASON 1"));
        assert!(!never_remembered(episode, "Constellation"));
        // Empty text matches nothing, so nothing is left out by default.
        assert!(!never_remembered(episode, ""));
    }
}
