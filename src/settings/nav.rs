use gpui::{prelude::*, *};

use super::{Category, SettingsWindow};
use crate::{player::icon::icon, theme::Theme};

const NAV_WIDTH: Pixels = px(200.);
const ITEM_WIDTH: Pixels = px(188.);

/// The category list, grouped into sections as in the design.
const SECTIONS: &[(&str, &[Category])] = &[
    (
        "App",
        &[
            Category::General,
            Category::Interface,
            Category::Privacy,
            Category::Controls,
        ],
    ),
    (
        "Media",
        &[
            Category::Playback,
            Category::Video,
            Category::Audio,
            Category::Subtitles,
            Category::Library,
        ],
    ),
    (
        "System",
        &[
            Category::Network,
            Category::Performance,
            Category::Recording,
            Category::Extensions,
        ],
    ),
];

pub fn nav(theme: &Theme, selected: Category, cx: &Context<SettingsWindow>) -> impl IntoElement {
    let mut panel = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .w(NAV_WIDTH)
        .flex_1()
        .p(px(6.))
        .rounded(px(6.))
        .bg(theme.settings_nav_panel);

    for (section, categories) in SECTIONS {
        panel = panel.child(
            div()
                .w_full()
                .px(px(10.))
                .py(px(8.))
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(*section),
        );
        for category in categories.iter() {
            panel = panel.child(category_item(theme, *category, *category == selected, cx));
        }
    }

    div()
        .flex()
        .flex_none()
        .h_full()
        .p(px(8.))
        .bg(theme.sidebar_background)
        .child(panel)
}

fn category_item(
    theme: &Theme,
    category: Category,
    selected: bool,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    let (label, icon_name) = category_info(category);
    // Some selected icons turn orange, as in the design.
    let (icon_name, color) = match (selected, active_icon(category)) {
        (true, Some(active)) => (active, theme.accent),
        (true, None) => (icon_name, theme.fg_bright),
        (false, _) => (icon_name, theme.fg_secondary),
    };

    let mut item = div()
        .id(label)
        .flex()
        .items_center()
        .gap(px(8.))
        .w(ITEM_WIDTH)
        .p(px(4.))
        .rounded(px(2.))
        .cursor_pointer()
        .text_sm()
        .text_color(color)
        .hover(|style| style.bg(theme.hover))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.category = category;
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(32.))
                .h(px(32.))
                .flex_none()
                .child(icon(icon_name, px(24.), color)),
        )
        .child(label);

    if selected {
        item = item.bg(theme.settings_nav_selected);
    }
    item
}

/// The orange variant of a category icon, shown when it is selected.
fn active_icon(category: Category) -> Option<&'static str> {
    match category {
        Category::Interface => Some("settings-interface-active"),
        Category::Privacy => Some("settings-privacy-active"),
        Category::Playback => Some("settings-playback-active"),
        Category::Video => Some("settings-video-active"),
        // The Audio icon is the same shape in both states; only its colour changes.
        Category::Audio => Some("settings-audio"),
        Category::Controls => Some("settings-controls"),
        Category::Subtitles => Some("settings-subtitles"),
        Category::Library => Some("settings-library"),
        Category::Network => Some("settings-network"),
        Category::Performance => Some("settings-performance"),
        Category::Recording => Some("settings-recording"),
        Category::Extensions => Some("settings-extensions"),
        _ => None,
    }
}

fn category_info(category: Category) -> (&'static str, &'static str) {
    match category {
        Category::General => ("General", "settings-general"),
        Category::Interface => ("Interface", "settings-interface"),
        Category::Privacy => ("Privacy", "settings-privacy"),
        Category::Controls => ("Controls", "settings-controls"),
        Category::Playback => ("Playback", "settings-playback"),
        Category::Video => ("Video", "settings-video"),
        Category::Audio => ("Audio", "settings-audio"),
        Category::Subtitles => ("Subtitles", "settings-subtitles"),
        Category::Library => ("Library", "settings-library"),
        Category::Network => ("Network", "settings-network"),
        Category::Performance => ("Performance", "settings-performance"),
        Category::Recording => ("Recording", "settings-recording"),
        Category::Extensions => ("Extensions", "settings-extensions"),
    }
}
