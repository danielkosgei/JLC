//! The saved choices from the first-run setup. The file's presence marks the
//! setup as finished, so it only opens once.

use std::path::PathBuf;

use crate::media;

/// The theme (0 Light, 1 Dark, 2 System), the accent colour (an index into the
/// swatches), and the media folder that fills the Videos place.
#[derive(Clone)]
pub struct Prefs {
    pub theme: usize,
    pub accent: usize,
    pub media_folder: PathBuf,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: 1,
            accent: 0,
            media_folder: media::default_folder(),
        }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join(env!("CARGO_PKG_NAME")).join("prefs"))
}

/// The saved choices, or `None` if the setup has not been finished.
pub fn load() -> Option<Prefs> {
    let text = std::fs::read_to_string(path()?).ok()?;
    let mut prefs = Prefs::default();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("theme=") {
            prefs.theme = value.parse().unwrap_or(prefs.theme);
        } else if let Some(value) = line.strip_prefix("accent=") {
            prefs.accent = value.parse().unwrap_or(prefs.accent);
        } else if let Some(value) = line.strip_prefix("media_folder=") {
            prefs.media_folder = PathBuf::from(value);
        }
    }
    Some(prefs)
}

/// Saves the choices, and marks the setup as finished.
pub fn save(prefs: Prefs) {
    if let Some(path) = path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(
            path,
            format!(
                "theme={}\naccent={}\nmedia_folder={}\n",
                prefs.theme,
                prefs.accent,
                prefs.media_folder.display()
            ),
        );
    }
}
