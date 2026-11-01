//! The Library page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. Two rows are disabled in the design, so their switches are
//! shown faded and do nothing.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, widgets::*};
use crate::{prefs, theme::Theme};

/// The switches on this page that can be changed.
pub struct LibrarySettings {
    pub one_window: bool,
    pub media_library: bool,
}

impl Default for LibrarySettings {
    fn default() -> Self {
        Self {
            one_window: false,
            media_library: true,
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &LibrarySettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(opening_files(theme, settings, cx))
        .child(metadata(theme, settings, cx))
        .child(advanced_options(theme))
}

fn opening_files(
    theme: &Theme,
    settings: &LibrarySettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Opening Files")
        .child(row_with_info(
            theme,
            concat!("Only allow one ", env!("APP_NAME"), " window"),
            toggle(
                theme,
                "toggle-one-window",
                settings.one_window,
                cx.listener(|this, _, _, cx| {
                    this.library.one_window = !this.library.one_window;
                    cx.notify();
                }),
            ),
        ))
        .child(disabled_row(
            theme,
            "Apply to files opened from the file manager",
        ))
        .child(disabled_row(
            theme,
            "Add to the playlist instead of replacing it",
        ))
        .child(row_with_info(
            theme,
            "When opening a folder",
            // Shown Include subfolders, This folder only; saved as on and off.
            segmented(
                theme,
                &["Include subfolders", "This folder only"],
                if prefs::include_subfolders() { 0 } else { 1 },
                |index, window, _| {
                    prefs::set_include_subfolders(index == 0);
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Show hidden files",
            toggle(
                theme,
                "toggle-show-hidden",
                prefs::load().unwrap_or_default().show_hidden,
                cx.listener(|_, _, _, cx| {
                    let show = !prefs::load().unwrap_or_default().show_hidden;
                    prefs::set_show_hidden(show);
                    cx.notify();
                }),
            ),
        ))
}

fn metadata(
    theme: &Theme,
    settings: &LibrarySettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Metadata & Artwork")
        .child(row_with_info(
            theme,
            "Fetch titles and artwork",
            dropdown(theme, "From the file only"),
        ))
        .child(row_with_info(
            theme,
            "Use the media library",
            toggle(
                theme,
                "toggle-media-library",
                settings.media_library,
                cx.listener(|this, _, _, cx| {
                    this.library.media_library = !this.library.media_library;
                    cx.notify();
                }),
            ),
        ))
}

/// A row that is greyed out and cannot be changed. Its switch is OFF and
/// does nothing when pressed.
fn disabled_row(theme: &Theme, label: &'static str) -> impl IntoElement {
    div().opacity(0.35).child(row_with_info(
        theme,
        label,
        toggle(theme, "toggle-disabled", false, |_, _, _| {}),
    ))
}
