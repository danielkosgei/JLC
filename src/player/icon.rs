use std::sync::Arc;

use gpui::{prelude::*, *};

use crate::theme::Theme;

/// Icons whose Figma wrapper is `-scale-y-100 rotate-180`. That combination
/// mirrors the artwork horizontally, so these are mirrored back here.
const MIRRORED: &[&str] = &[
    "folder",
    "win-minimize",
    "win-maximize",
    "win-fullscreen",
    "win-close",
    "rail-home",
    "rail-stream",
    "rail-history",
    "header-more",
    "header-open",
    "arrow-left",
    "arrow-right",
    "volume",
    "settings-video",
    "settings-library",
    "settings-network",
    "settings-chevron-down",
    "settings-chevron-right",
    "settings-close",
];

/// A bundled Figma icon from `assets/icons/vlc`, tinted with `color`.
///
/// Figma exports are single-colour masks, so gpui recolours them with the
/// text colour instead of keeping the original fill.
pub fn icon(name: &str, edge: Pixels, color: Hsla) -> Svg {
    let icon = svg()
        .path(format!("icons/vlc/{name}.svg"))
        .size(edge)
        .flex_none()
        .text_color(color);

    if MIRRORED.contains(&name) {
        icon.with_transformation(Transformation::scale(size(-1., 1.)))
    } else {
        icon
    }
}

/// A two-tone icon from the design. Its colours are fixed in the file, so they
/// are swapped for the theme's: the main accent, the dimmer accent, and grey.
pub fn duo(theme: &Theme, name: &str) -> AnyElement {
    duo_sized(theme, name, px(24.))
}

/// A two-tone icon at a given size.
pub fn duo_sized(theme: &Theme, name: &str, edge: Pixels) -> AnyElement {
    let source = match name {
        "play" => include_str!("../../assets/icons/duo/play.svg"),
        "stop" => include_str!("../../assets/icons/duo/stop.svg"),
        "prev" => include_str!("../../assets/icons/duo/prev.svg"),
        "next" => include_str!("../../assets/icons/duo/next.svg"),
        "record" => include_str!("../../assets/icons/duo/record.svg"),
        "hide-ui" => include_str!("../../assets/icons/duo/hide-ui.svg"),
        "playback" => include_str!("../../assets/icons/duo/playback.svg"),
        "video" => include_str!("../../assets/icons/duo/video.svg"),
        "audio" => include_str!("../../assets/icons/duo/audio.svg"),
        "subtitles" => include_str!("../../assets/icons/duo/subtitles.svg"),
        "settings" => include_str!("../../assets/icons/duo/settings.svg"),
        "playlist" => include_str!("../../assets/icons/duo/playlist.svg"),
        "bookmarks" => include_str!("../../assets/icons/duo/bookmarks.svg"),
        "chapters" => include_str!("../../assets/icons/duo/chapters.svg"),
        "open-media" => include_str!("../../assets/icons/duo/open-media.svg"),
        "quit" => include_str!("../../assets/icons/duo/quit.svg"),
        "recent" => include_str!("../../assets/icons/duo/recent.svg"),
        "streaming" => include_str!("../../assets/icons/duo/streaming.svg"),
        "folder" => include_str!("../../assets/icons/duo/folder.svg"),
        "swap" => include_str!("../../assets/icons/duo/swap.svg"),
        "paint" => include_str!("../../assets/icons/duo/paint.svg"),
        "profile" => include_str!("../../assets/icons/duo/profile.svg"),
        "info" => include_str!("../../assets/icons/duo/info.svg"),
        "disc" => include_str!("../../assets/icons/duo/disc.svg"),
        "capture-device" => include_str!("../../assets/icons/duo/capture-device.svg"),
        "hotkeys" => include_str!("../../assets/icons/duo/hotkeys.svg"),
        "check" => include_str!("../../assets/icons/duo/check.svg"),
        "favorite" => include_str!("../../assets/icons/duo/favorite.svg"),
        "queue" => include_str!("../../assets/icons/duo/queue.svg"),
        "go-source" => include_str!("../../assets/icons/duo/go-source.svg"),
        "add" => include_str!("../../assets/icons/duo/add.svg"),
        "new-folder" => include_str!("../../assets/icons/duo/new-folder.svg"),
        "resync" => include_str!("../../assets/icons/duo/resync.svg"),
        "shuffle" => include_str!("../../assets/icons/duo/shuffle.svg"),
        _ => include_str!("../../assets/icons/duo/export.svg"),
    };
    // SVG images are drawn with red and blue swapped, so the colours are written
    // that way round.
    let hex = |color: Hsla| {
        let color: Rgba = color.into();
        format!(
            "#{:02X}{:02X}{:02X}",
            (color.b * 255.0).round() as u8,
            (color.g * 255.0).round() as u8,
            (color.r * 255.0).round() as u8
        )
    };
    let svg = source
        .replace("#D37918", &hex(theme.accent))
        .replace("#AB6314", &hex(theme.accent_dim))
        .replace("#8F8F8F", &hex(theme.fg_secondary));
    let image = Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()));
    img(image).size(edge).into_any_element()
}
