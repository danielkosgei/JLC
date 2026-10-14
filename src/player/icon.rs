use gpui::{prelude::*, *};

/// Icons whose Figma wrapper is `-scale-y-100 rotate-180`. That combination
/// mirrors the artwork horizontally, so these are mirrored back here.
const MIRRORED: &[&str] = &[
    "nav-menu",
    "nav-back",
    "nav-forward",
    "folder",
    "win-minimize",
    "win-maximize",
    "win-fullscreen",
    "win-close",
    "rail-home",
    "rail-media",
    "rail-music",
    "rail-stream",
    "header-more",
    "header-open",
    "arrow-left",
    "arrow-right",
    "volume",
    "settings-video",
    "settings-video-active",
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
