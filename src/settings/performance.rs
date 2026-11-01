//! The Performance page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The exports end partway through the Developer section, at
//! "Clock reference averaging", so anything below that is not built.

use gpui::{prelude::*, *};

use super::{
    subtitles::{option_cycle, option_toggle},
    widgets::*,
};
use crate::{player::icon::icon, prefs, theme::Theme};

const HARDWARE_DECODING: &[&str] = &["Automatic", "Off", "D3D11VA", "DXVA2"];
const DECODING_THREADS: &[&str] = &["0", "1", "2", "4", "8"];

pub fn page(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(decoding(theme))
        .child(smooth_playback(theme))
        .child(expanded_options(theme))
        .child(developer(theme))
}

fn decoding(theme: &Theme) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    let threads = options.decoding_threads.to_string();
    section(theme, "Decoding")
        .child(row_with_info(
            theme,
            "Hardware-accelerated decoding",
            option_cycle(
                theme,
                HARDWARE_DECODING,
                &options.hardware_decoding,
                |options, value| options.hardware_decoding = value.to_string(),
            ),
        ))
        .child(row_with_info(
            theme,
            "Video post-processing",
            dropdown(theme, "Off"),
        ))
        .child(row_with_info(
            theme,
            "Skip the H.264 loop filter",
            dropdown(theme, "Never"),
        ))
        .child(row_with_info(
            theme,
            "Decoding threads",
            option_cycle(theme, DECODING_THREADS, &threads, |options, value| {
                options.decoding_threads = value.parse().unwrap_or(0)
            }),
        ))
}

fn smooth_playback(theme: &Theme) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    section(theme, "Smooth Playback")
        .child(row(
            theme,
            "Drop frames when the system can't keep up",
            option_toggle(
                theme,
                "toggle-drop-frames",
                options.drop_late_frames,
                |options, on| options.drop_late_frames = on,
            ),
        ))
        .child(row(
            theme,
            concat!("Give ", env!("APP_NAME"), " real-time priority"),
            option_toggle(
                theme,
                "toggle-realtime-priority",
                options.realtime_priority,
                |options, on| options.realtime_priority = on,
            ),
        ))
        .child(row_with_info(
            theme,
            "Process priority",
            value_field(theme, "0"),
        ))
        .child(row(theme, "Rescan plugins", wide_button(theme, "Rescan")))
}

fn developer(theme: &Theme) -> impl IntoElement {
    section(theme, "Developer")
        .child(row_with_info(
            theme,
            "Encoder",
            dropdown(theme, "Automatic"),
        ))
        .child(row_with_info(
            theme,
            "Decoder",
            dropdown(theme, "Automatic"),
        ))
        .child(row_with_info(
            theme,
            "Clock synchronisation",
            dropdown(theme, "Default"),
        ))
        .child(row_with_info(
            theme,
            "Clock jitter",
            value_field(theme, "5000 ms"),
        ))
        .child(row_with_info(
            theme,
            "Clock reference averaging",
            value_field(theme, "40"),
        ))
}

/// The bar that expands the advanced options. Its chevron points down, unlike
/// the right-pointing bar on the other pages.
fn expanded_options(theme: &Theme) -> impl IntoElement {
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
        .child(icon("settings-chevron-down", px(24.), theme.fg_secondary))
}

/// A full-width button. It does nothing yet.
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
