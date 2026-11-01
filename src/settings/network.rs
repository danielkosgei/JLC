//! The Network page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The four buffering fields are disabled in the design, so
//! they are shown faded and do nothing.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, subtitles::option_cycle, widgets::*};
use crate::{prefs, theme::Theme};

const BUFFERING: &[&str] = &["Low", "Normal", "High"];

/// The switches on this page that can be changed.
pub struct NetworkSettings {
    pub verify_certificates: bool,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            verify_certificates: true,
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &NetworkSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(buffering(theme))
        .child(proxy(theme))
        .child(security(theme, settings, cx))
        .child(advanced_options(theme))
}

fn buffering(theme: &Theme) -> impl IntoElement {
    section(theme, "Buffering")
        .child(row_with_info(
            theme,
            "Buffering",
            option_cycle(
                theme,
                BUFFERING,
                &prefs::load().unwrap_or_default().options.buffering,
                |options, value| options.buffering = value.to_string(),
            ),
        ))
        .child(disabled_row(theme, "Local files"))
        .child(disabled_row(theme, "Discs"))
        .child(disabled_row(theme, "Network streams"))
        .child(disabled_row(theme, "Live capture"))
}

fn proxy(theme: &Theme) -> impl IntoElement {
    section(theme, "Proxy")
        .child(row_with_info(
            theme,
            "HTTP proxy",
            value_field(theme, "System proxy"),
        ))
        .child(row_with_info(
            theme,
            "HTTP proxy password",
            value_field(theme, ""),
        ))
}

fn security(
    theme: &Theme,
    settings: &NetworkSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Security")
        .child(row_with_info(
            theme,
            "Verify certificates against the system trust store",
            toggle(
                theme,
                "toggle-verify-certificates",
                settings.verify_certificates,
                cx.listener(|this, _, _, cx| {
                    this.network.verify_certificates = !this.network.verify_certificates;
                    cx.notify();
                }),
            ),
        ))
        .child(row_with_info(
            theme,
            "Cipher preference",
            dropdown(theme, "Balanced"),
        ))
}

/// A row that is greyed out and cannot be edited.
fn disabled_row(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .opacity(0.35)
        .child(row(theme, label, value_field(theme, "")))
}
