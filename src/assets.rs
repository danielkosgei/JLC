//! Bundled Figma icons for the player screens, served to gpui's `svg()` by path.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Every icon in `assets/icons/vlc`. Keys are the paths passed to `svg().path(...)`.
const ICONS: &[(&str, &[u8])] = &[
    (
        "icons/vlc/arrow-left.svg",
        include_bytes!("../assets/icons/vlc/arrow-left.svg"),
    ),
    (
        "icons/vlc/arrow-right.svg",
        include_bytes!("../assets/icons/vlc/arrow-right.svg"),
    ),
    (
        "icons/vlc/artist.svg",
        include_bytes!("../assets/icons/vlc/artist.svg"),
    ),
    (
        "icons/vlc/chevron-right.svg",
        include_bytes!("../assets/icons/vlc/chevron-right.svg"),
    ),
    (
        "icons/vlc/ctl-audio.svg",
        include_bytes!("../assets/icons/vlc/ctl-audio.svg"),
    ),
    (
        "icons/vlc/ctl-queue.svg",
        include_bytes!("../assets/icons/vlc/ctl-queue.svg"),
    ),
    (
        "icons/vlc/ctl-settings.svg",
        include_bytes!("../assets/icons/vlc/ctl-settings.svg"),
    ),
    (
        "icons/vlc/ctl-subtitles.svg",
        include_bytes!("../assets/icons/vlc/ctl-subtitles.svg"),
    ),
    (
        "icons/vlc/folder.svg",
        include_bytes!("../assets/icons/vlc/folder.svg"),
    ),
    (
        "icons/vlc/genre.svg",
        include_bytes!("../assets/icons/vlc/genre.svg"),
    ),
    (
        "icons/vlc/header-more.svg",
        include_bytes!("../assets/icons/vlc/header-more.svg"),
    ),
    (
        "icons/vlc/header-open.svg",
        include_bytes!("../assets/icons/vlc/header-open.svg"),
    ),
    (
        "icons/vlc/logo.svg",
        include_bytes!("../assets/icons/vlc/logo.svg"),
    ),
    (
        "icons/vlc/nav-back.svg",
        include_bytes!("../assets/icons/vlc/nav-back.svg"),
    ),
    (
        "icons/vlc/nav-forward.svg",
        include_bytes!("../assets/icons/vlc/nav-forward.svg"),
    ),
    (
        "icons/vlc/nav-menu.svg",
        include_bytes!("../assets/icons/vlc/nav-menu.svg"),
    ),
    (
        "icons/vlc/next.svg",
        include_bytes!("../assets/icons/vlc/next.svg"),
    ),
    (
        "icons/vlc/play.svg",
        include_bytes!("../assets/icons/vlc/play.svg"),
    ),
    (
        "icons/vlc/plus.svg",
        include_bytes!("../assets/icons/vlc/plus.svg"),
    ),
    (
        "icons/vlc/prev.svg",
        include_bytes!("../assets/icons/vlc/prev.svg"),
    ),
    (
        "icons/vlc/rail-add.svg",
        include_bytes!("../assets/icons/vlc/rail-add.svg"),
    ),
    (
        "icons/vlc/rail-history.svg",
        include_bytes!("../assets/icons/vlc/rail-history.svg"),
    ),
    (
        "icons/vlc/rail-home.svg",
        include_bytes!("../assets/icons/vlc/rail-home.svg"),
    ),
    (
        "icons/vlc/rail-media.svg",
        include_bytes!("../assets/icons/vlc/rail-media.svg"),
    ),
    (
        "icons/vlc/rail-music.svg",
        include_bytes!("../assets/icons/vlc/rail-music.svg"),
    ),
    (
        "icons/vlc/rail-network.svg",
        include_bytes!("../assets/icons/vlc/rail-network.svg"),
    ),
    (
        "icons/vlc/rail-playlist.svg",
        include_bytes!("../assets/icons/vlc/rail-playlist.svg"),
    ),
    (
        "icons/vlc/rail-stream.svg",
        include_bytes!("../assets/icons/vlc/rail-stream.svg"),
    ),
    (
        "icons/vlc/sidebar-search.svg",
        include_bytes!("../assets/icons/vlc/sidebar-search.svg"),
    ),
    (
        "icons/vlc/sidebar-sort.svg",
        include_bytes!("../assets/icons/vlc/sidebar-sort.svg"),
    ),
    (
        "icons/vlc/sidebar-view.svg",
        include_bytes!("../assets/icons/vlc/sidebar-view.svg"),
    ),
    (
        "icons/vlc/volume.svg",
        include_bytes!("../assets/icons/vlc/volume.svg"),
    ),
    (
        "icons/vlc/win-close.svg",
        include_bytes!("../assets/icons/vlc/win-close.svg"),
    ),
    (
        "icons/vlc/win-fullscreen.svg",
        include_bytes!("../assets/icons/vlc/win-fullscreen.svg"),
    ),
    (
        "icons/vlc/win-maximize.svg",
        include_bytes!("../assets/icons/vlc/win-maximize.svg"),
    ),
    (
        "icons/vlc/win-minimize.svg",
        include_bytes!("../assets/icons/vlc/win-minimize.svg"),
    ),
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
