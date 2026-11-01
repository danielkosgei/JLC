//! The General page of the global settings.

use gpui::{prelude::*, *};

use super::{SettingsWindow, widgets::*};
use crate::{
    player::icon::icon,
    prefs,
    theme::{self, Theme},
};

/// Values behind the toggles on this page. Only these change; the other
/// controls show their default state.
#[derive(Default)]
pub struct GeneralSettings {
    pub check_updates: bool,
    pub developer_mode: bool,
}

const LOG_DETAILS: &[&str] = &["Errors only", "Everything"];

pub fn page(
    theme: &Theme,
    settings: &GeneralSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(appearance(theme))
        .child(startup(theme, settings, cx))
        .child(diagnostics(theme, settings, cx))
        .child(advanced_options(theme))
}

fn appearance(theme: &Theme) -> impl IntoElement {
    let saved = prefs::load().unwrap_or_default();
    section(theme, "Appearance")
        .child(row(theme, "Interface language", dropdown(theme, "English")))
        .child(row(
            theme,
            "Theme",
            // Shown Dark, Light, System; saved as 1, 0, 2.
            segmented(
                theme,
                &["Dark", "Light", "System"],
                [1, 0, 2]
                    .iter()
                    .position(|&choice| choice == saved.theme)
                    .unwrap_or(2),
                |index, _, cx| theme::set_choice(cx, [1, 0, 2][index]),
            ),
        ))
        .child(row(
            theme,
            "Accent color",
            swatches(theme, saved.accent, |index, _, cx| {
                theme::set_accent(cx, index)
            }),
        ))
}

fn startup(
    theme: &Theme,
    settings: &GeneralSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Startup")
        .child(row_with_info(
            theme,
            "Show confirmation and error dialogs",
            toggle(
                theme,
                "toggle-confirm-dialogs",
                prefs::load().unwrap_or_default().show_dialogs,
                |_, window, _| {
                    prefs::set_show_dialogs(!prefs::show_dialogs());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Check for updates automatically",
            toggle(
                theme,
                "toggle-check-updates",
                settings.check_updates,
                cx.listener(|this, _, _, cx| {
                    this.general.check_updates = !this.general.check_updates;
                    cx.notify();
                }),
            ),
        ))
}

fn diagnostics(
    theme: &Theme,
    settings: &GeneralSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Diagnostics")
        .child(row_with_info(
            theme,
            "Developer mode",
            toggle(
                theme,
                "toggle-developer-mode",
                settings.developer_mode,
                cx.listener(|this, _, _, cx| {
                    this.general.developer_mode = !this.general.developer_mode;
                    cx.notify();
                }),
            ),
        ))
        .child(row_with_info(
            theme,
            "Save a log",
            toggle(
                theme,
                "toggle-save-log",
                prefs::save_log(),
                |_, window, _| {
                    prefs::set_save_log(!prefs::save_log());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Log file",
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .w(px(320.))
                .child(folder_field(
                    theme,
                    &crate::logfile::path().unwrap_or_default(),
                ))
                .child(browse_button(theme)),
        ))
        .child(row_with_info(
            theme,
            "Log details",
            pref_cycle(
                theme,
                LOG_DETAILS,
                &prefs::log_detail(),
                prefs::set_log_detail,
            ),
        ))
}

pub fn advanced_options(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .w_full()
        .h(px(38.))
        .rounded(px(2.))
        .bg(theme.settings_button)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child("Advanced Options")
        .child(icon("settings-chevron-right", px(24.), theme.fg_secondary))
}
