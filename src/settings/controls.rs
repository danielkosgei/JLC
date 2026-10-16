//! The Controls page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The exports end at the "Port" field, so anything below it is
//! not built.

use gpui::{prelude::*, *};

use super::{SettingsWindow, widgets::*};
use crate::theme::Theme;

#[derive(Default)]
pub struct ControlsSettings {
    pub reverse_scroll: bool,
    pub web_remote: bool,
}

pub fn page(
    theme: &Theme,
    settings: &ControlsSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(keyboard_shortcuts(theme))
        .child(skip_amounts(theme))
        .child(mouse(theme, settings, cx))
        .child(remotes(theme, settings, cx))
}

fn keyboard_shortcuts(theme: &Theme) -> impl IntoElement {
    section(theme, "Keyboard Shortcuts")
        .child(row(
            theme,
            "Defaults",
            wide_button(theme, "Edit Keyboard Shortcuts"),
        ))
        .child(row(
            theme,
            "Reset all shortcuts",
            wide_button(theme, "Reset"),
        ))
}

fn skip_amounts(theme: &Theme) -> impl IntoElement {
    let short = crate::prefs::load().unwrap_or_default().short_skip_seconds;
    section(theme, "Skip Amounts")
        .child(row(theme, "Very short skip", value_field(theme, "3 s")))
        .child(row(
            theme,
            "Short skip",
            stepper(theme, format!("{short} s"), move |step, window, _| {
                let seconds = (short as i64 + step as i64).max(1) as u32;
                crate::prefs::set_short_skip(seconds);
                window.refresh();
            }),
        ))
        .child(row(theme, "Medium skip", value_field(theme, "60 s")))
        .child(row(theme, "Long skip", value_field(theme, "300 s")))
}

fn mouse(
    theme: &Theme,
    settings: &ControlsSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Mouse")
        .child(row(
            theme,
            "Single click on the video",
            dropdown(theme, "Play / Pause"),
        ))
        .child(row(
            theme,
            "Double click on the video",
            dropdown(theme, "Toggle fullscreen"),
        ))
        .child(row(theme, "Scroll wheel", dropdown(theme, "Volume")))
        .child(row(theme, "Horizontal scroll", dropdown(theme, "Seek")))
        .child(row(
            theme,
            "Reverse scroll direction",
            toggle(
                theme,
                "toggle-reverse-scroll",
                settings.reverse_scroll,
                cx.listener(|this, _, _, cx| {
                    this.controls.reverse_scroll = !this.controls.reverse_scroll;
                    cx.notify();
                }),
            ),
        ))
}

fn remotes(
    theme: &Theme,
    settings: &ControlsSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Remotes")
        .child(row(
            theme,
            "Web remote control",
            toggle(
                theme,
                "toggle-web-remote",
                settings.web_remote,
                cx.listener(|this, _, _, cx| {
                    this.controls.web_remote = !this.controls.web_remote;
                    cx.notify();
                }),
            ),
        ))
        .child(row(theme, "Port", value_field(theme, "")))
}

/// A full-width button, as used for the shortcut actions. It does nothing yet.
fn wide_button(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(320.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(label)
}
