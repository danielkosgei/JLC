//! The Privacy page of the settings window.

use gpui::{prelude::*, *};

use super::{SettingsWindow, widgets::*};
use crate::theme::Theme;

/// The switches on this page.
pub struct PrivacySettings {
    pub save_recent: bool,
    pub remember_position: bool,
    pub fetch_metadata: bool,
    pub lastfm_submit: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            save_recent: true,
            remember_position: true,
            fetch_metadata: false,
            lastfm_submit: false,
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &PrivacySettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(history(theme, settings, cx))
        .child(network(theme, settings, cx))
}

fn history(
    theme: &Theme,
    settings: &PrivacySettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "History")
        .child(row_with_info(
            theme,
            "Save recently played items",
            toggle(
                theme,
                "toggle-save-recent",
                settings.save_recent,
                cx.listener(|this, _, _, cx| {
                    this.privacy.save_recent = !this.privacy.save_recent;
                    cx.notify();
                }),
            ),
        ))
        .child(row_with_info(
            theme,
            "Remember the playback position",
            toggle(
                theme,
                "toggle-remember-position",
                settings.remember_position,
                cx.listener(|this, _, _, cx| {
                    this.privacy.remember_position = !this.privacy.remember_position;
                    cx.notify();
                }),
            ),
        ))
        .child(row_with_info(
            theme,
            "Never remember items matching",
            wide_field(theme),
        ))
        .child(row_with_info(
            theme,
            "Clear history now",
            div()
                .id("clear-history")
                .cursor_pointer()
                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                    crate::alert::confirm(
                        cx,
                        "Clear history",
                        "Clear the history of watched files? This can't be undone.",
                        "Clear",
                        crate::progress::clear,
                    );
                    cx.notify();
                }))
                .child(action_button(theme, "Clear")),
        ))
}

fn network(
    theme: &Theme,
    settings: &PrivacySettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Network")
        .child(row_with_info(
            theme,
            "Fetch titles and cover art from the internet",
            toggle(
                theme,
                "toggle-fetch-metadata",
                settings.fetch_metadata,
                cx.listener(|this, _, _, cx| {
                    this.privacy.fetch_metadata = !this.privacy.fetch_metadata;
                    cx.notify();
                }),
            ),
        ))
        .child(row_with_info(
            theme,
            "Submit played tracks to last.fm",
            toggle(
                theme,
                "toggle-lastfm-submit",
                settings.lastfm_submit,
                cx.listener(|this, _, _, cx| {
                    this.privacy.lastfm_submit = !this.privacy.lastfm_submit;
                    cx.notify();
                }),
            ),
        ))
        .child(row_with_info(theme, "Last.fm username", wide_field(theme)))
        .child(row_with_info(
            theme,
            "Last.fm submission URL",
            wide_field(theme),
        ))
}

/// A 320px text field, as used on this page. It is empty and not editable yet.
fn wide_field(theme: &Theme) -> impl IntoElement {
    div()
        .w(px(320.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
}
