//! The Extensions page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The export covers the whole page, so nothing is missing.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, widgets::*};
use crate::theme::Theme;

/// The switch on this page that can be changed.
pub struct ExtensionSettings {
    pub load_on_startup: bool,
}

impl Default for ExtensionSettings {
    fn default() -> Self {
        Self {
            load_on_startup: true,
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &ExtensionSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(add_ons(theme, settings, cx))
        .child(advanced_options(theme))
}

fn add_ons(
    theme: &Theme,
    settings: &ExtensionSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .w_full()
        .child(
            div()
                .py(px(10.))
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.fg_heading)
                .child("Add-ons"),
        )
        .child(extension_list(theme))
        .child(action_bar(theme))
        .child(row(
            theme,
            "Load add-ons on startup",
            toggle(
                theme,
                "toggle-load-addons",
                settings.load_on_startup,
                cx.listener(|this, _, _, cx| {
                    this.extensions.load_on_startup = !this.extensions.load_on_startup;
                    cx.notify();
                }),
            ),
        ))
}

/// The empty list of installed add-ons.
fn extension_list(theme: &Theme) -> impl IntoElement {
    div()
        .w_full()
        .h(px(192.))
        .rounded(px(4.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
}

/// The search field on the left, and Find more, Add and Remove on the right.
/// The buttons do nothing yet.
fn action_bar(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .w(px(210.))
                .h(px(36.))
                .px(px(12.))
                .rounded(px(6.))
                .bg(theme.settings_search)
                .text_sm()
                .text_color(theme.fg_disabled)
                .child("Search"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(action_button_wide(theme, "Find more extensions", 185.))
                .child(action_button_wide(theme, "Add", 100.))
                .child(action_button_wide(theme, "Remove", 100.)),
        )
}

/// A small grey button of the given width.
fn action_button_wide(theme: &Theme, label: &'static str, width: f32) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(width))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.fg_secondary)
        .child(label)
}
