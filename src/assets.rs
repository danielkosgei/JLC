//! Bundled Figma icons for the player and settings screens, served to gpui's `svg()` by path.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Every icon in `assets/icons/vlc`. Keys are the paths passed to `svg().path(...)`.
const ICONS: &[(&str, &[u8])] = &[
    ("icons/vlc/arrow-left.svg", include_bytes!("../assets/icons/vlc/arrow-left.svg")),
    ("icons/vlc/arrow-right.svg", include_bytes!("../assets/icons/vlc/arrow-right.svg")),
    ("icons/vlc/artist.svg", include_bytes!("../assets/icons/vlc/artist.svg")),
    ("icons/vlc/chevron-right.svg", include_bytes!("../assets/icons/vlc/chevron-right.svg")),
    ("icons/vlc/ctl-audio.svg", include_bytes!("../assets/icons/vlc/ctl-audio.svg")),
    ("icons/vlc/ctl-queue.svg", include_bytes!("../assets/icons/vlc/ctl-queue.svg")),
    ("icons/vlc/ctl-settings.svg", include_bytes!("../assets/icons/vlc/ctl-settings.svg")),
    ("icons/vlc/ctl-subtitles.svg", include_bytes!("../assets/icons/vlc/ctl-subtitles.svg")),
    ("icons/vlc/folder.svg", include_bytes!("../assets/icons/vlc/folder.svg")),
    ("icons/vlc/genre.svg", include_bytes!("../assets/icons/vlc/genre.svg")),
    ("icons/vlc/header-more.svg", include_bytes!("../assets/icons/vlc/header-more.svg")),
    ("icons/vlc/header-open.svg", include_bytes!("../assets/icons/vlc/header-open.svg")),
    ("icons/vlc/logo.svg", include_bytes!("../assets/icons/vlc/logo.svg")),
    ("icons/vlc/nav-back.svg", include_bytes!("../assets/icons/vlc/nav-back.svg")),
    ("icons/vlc/nav-forward.svg", include_bytes!("../assets/icons/vlc/nav-forward.svg")),
    ("icons/vlc/nav-menu.svg", include_bytes!("../assets/icons/vlc/nav-menu.svg")),
    ("icons/vlc/next.svg", include_bytes!("../assets/icons/vlc/next.svg")),
    ("icons/vlc/play.svg", include_bytes!("../assets/icons/vlc/play.svg")),
    ("icons/vlc/plus.svg", include_bytes!("../assets/icons/vlc/plus.svg")),
    ("icons/vlc/prev.svg", include_bytes!("../assets/icons/vlc/prev.svg")),
    ("icons/vlc/rail-add.svg", include_bytes!("../assets/icons/vlc/rail-add.svg")),
    ("icons/vlc/rail-history.svg", include_bytes!("../assets/icons/vlc/rail-history.svg")),
    ("icons/vlc/rail-home.svg", include_bytes!("../assets/icons/vlc/rail-home.svg")),
    ("icons/vlc/rail-media.svg", include_bytes!("../assets/icons/vlc/rail-media.svg")),
    ("icons/vlc/rail-music.svg", include_bytes!("../assets/icons/vlc/rail-music.svg")),
    ("icons/vlc/rail-network.svg", include_bytes!("../assets/icons/vlc/rail-network.svg")),
    ("icons/vlc/rail-playlist.svg", include_bytes!("../assets/icons/vlc/rail-playlist.svg")),
    ("icons/vlc/rail-stream.svg", include_bytes!("../assets/icons/vlc/rail-stream.svg")),
    ("icons/vlc/settings-audio.svg", include_bytes!("../assets/icons/vlc/settings-audio.svg")),
    ("icons/vlc/settings-chevron-down.svg", include_bytes!("../assets/icons/vlc/settings-chevron-down.svg")),
    ("icons/vlc/settings-chevron-right.svg", include_bytes!("../assets/icons/vlc/settings-chevron-right.svg")),
    ("icons/vlc/settings-close.svg", include_bytes!("../assets/icons/vlc/settings-close.svg")),
    ("icons/vlc/settings-controls.svg", include_bytes!("../assets/icons/vlc/settings-controls.svg")),
    ("icons/vlc/settings-extensions.svg", include_bytes!("../assets/icons/vlc/settings-extensions.svg")),
    ("icons/vlc/settings-general.svg", include_bytes!("../assets/icons/vlc/settings-general.svg")),
    ("icons/vlc/settings-info.svg", include_bytes!("../assets/icons/vlc/settings-info.svg")),
    ("icons/vlc/settings-interface-active.svg", include_bytes!("../assets/icons/vlc/settings-interface-active.svg")),
    ("icons/vlc/settings-interface.svg", include_bytes!("../assets/icons/vlc/settings-interface.svg")),
    ("icons/vlc/settings-library.svg", include_bytes!("../assets/icons/vlc/settings-library.svg")),
    ("icons/vlc/settings-network.svg", include_bytes!("../assets/icons/vlc/settings-network.svg")),
    ("icons/vlc/settings-performance.svg", include_bytes!("../assets/icons/vlc/settings-performance.svg")),
    ("icons/vlc/settings-playback-active.svg", include_bytes!("../assets/icons/vlc/settings-playback-active.svg")),
    ("icons/vlc/settings-playback.svg", include_bytes!("../assets/icons/vlc/settings-playback.svg")),
    ("icons/vlc/settings-privacy-active.svg", include_bytes!("../assets/icons/vlc/settings-privacy-active.svg")),
    ("icons/vlc/settings-privacy.svg", include_bytes!("../assets/icons/vlc/settings-privacy.svg")),
    ("icons/vlc/settings-recording.svg", include_bytes!("../assets/icons/vlc/settings-recording.svg")),
    ("icons/vlc/settings-search.svg", include_bytes!("../assets/icons/vlc/settings-search.svg")),
    ("icons/vlc/settings-subtitles.svg", include_bytes!("../assets/icons/vlc/settings-subtitles.svg")),
    ("icons/vlc/settings-video.svg", include_bytes!("../assets/icons/vlc/settings-video.svg")),
    ("icons/vlc/sidebar-search.svg", include_bytes!("../assets/icons/vlc/sidebar-search.svg")),
    ("icons/vlc/sidebar-sort.svg", include_bytes!("../assets/icons/vlc/sidebar-sort.svg")),
    ("icons/vlc/sidebar-view.svg", include_bytes!("../assets/icons/vlc/sidebar-view.svg")),
    ("icons/vlc/volume.svg", include_bytes!("../assets/icons/vlc/volume.svg")),
    ("icons/vlc/win-close.svg", include_bytes!("../assets/icons/vlc/win-close.svg")),
    ("icons/vlc/win-fullscreen.svg", include_bytes!("../assets/icons/vlc/win-fullscreen.svg")),
    ("icons/vlc/win-maximize.svg", include_bytes!("../assets/icons/vlc/win-maximize.svg")),
    ("icons/vlc/win-minimize.svg", include_bytes!("../assets/icons/vlc/win-minimize.svg")),
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(key, _)| *key == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
