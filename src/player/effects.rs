//! The expandable effect sections in the quick-settings panel: the video
//! essential sliders and the audio equalizer.
//!
//! Built from exported PNGs. Values are fixed until playback is wired up.

use gpui::{prelude::*, *};

use super::{PlayerView, icon::icon};
use crate::theme::Theme;

/// Which expandable section is open, if any.
#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    Equalizer,
    Essential,
}

/// A slider drawn with the design's track, fill and thumb. `fraction` places
/// the thumb from 0.0 (left) to 1.0 (right).
fn bar(theme: &Theme, fraction: f32) -> impl IntoElement {
    div()
        .relative()
        .w_full()
        .h(px(14.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .child(
            div()
                .absolute()
                .top(px(3.))
                .left(px(3.))
                .h(px(8.))
                .w(relative(fraction))
                .rounded(px(4.))
                .bg(theme.seek_played),
        )
        .child(
            div()
                .absolute()
                .top(px(-5.))
                .left(relative(fraction))
                .w(px(8.))
                .h(px(24.))
                .rounded(px(4.))
                .bg(theme.accent_dim),
        )
}

/// A labelled slider with its value on the right.
fn slider_row(
    theme: &Theme,
    label: &'static str,
    value: &'static str,
    fraction: f32,
) -> impl IntoElement {
    let mut title = div()
        .flex()
        .items_center()
        .justify_between()
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child(label);
    if !value.is_empty() {
        title = title.child(value);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(14.))
        .py(px(8.))
        .child(title)
        .child(bar(theme, fraction))
}

/// The heading of an expanded section, with a chevron to collapse it.
fn collapse_header(
    theme: &Theme,
    title: &'static str,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .id(title)
        .flex()
        .items_center()
        .justify_between()
        .h(px(40.))
        .px(px(14.))
        .cursor_pointer()
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child(title)
        .child(icon("settings-chevron-down", px(18.), theme.fg_tertiary))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.effect = None;
            cx.notify();
        }))
}

/// The video essential sliders, shown when "Expand Settings" is pressed.
pub fn essential(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(collapse_header(theme, "Collapse Settings", cx))
        .child(slider_row(theme, "Hue", "", 0.5))
        .child(slider_row(theme, "Brightness", "", 0.5))
        .child(slider_row(theme, "Contrast", "", 0.5))
        .child(slider_row(theme, "Saturation", "", 0.33))
        .child(slider_row(theme, "Gamma", "", 0.1))
        .child(slider_row(theme, "Sharpen Sigma", "", 0.0))
        .child(slider_row(theme, "Banding Removal Radius", "", 0.5))
        .child(slider_row(theme, "Film Grain Variance", "", 0.2))
}

/// The audio equalizer: a preamp and ten bands, each a vertical slider with
/// its value underneath. Shown when "Expand Settings" is pressed.
pub fn equalizer(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    const TRACK: f32 = 150.;
    let bands = [
        ("Preamp", "12.0", 0.8),
        ("60 Hz", "0.0", 0.5),
        ("170 Hz", "0.0", 0.5),
        ("310 Hz", "0.0", 0.5),
        ("600 Hz", "0.0", 0.5),
        ("1 KHz", "0.0", 0.5),
        ("3 KHz", "0.0", 0.5),
        ("6 KHz", "0.0", 0.5),
        ("12 KHz", "0.0", 0.5),
        ("14 KHz", "0.0", 0.5),
        ("16 KHz", "0.0", 0.5),
    ];

    let mut columns = div().flex().w_full().gap(px(2.)).px(px(8.));
    for (label, value, fraction) in bands {
        columns = columns.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .relative()
                        .w(px(6.))
                        .h(px(TRACK))
                        .rounded(px(3.))
                        .bg(theme.seek_track)
                        .child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .w_full()
                                .h(px(fraction * TRACK))
                                .rounded(px(3.))
                                .bg(theme.seek_played),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(-5.))
                                .top(px((1.0 - fraction) * TRACK - 4.))
                                .w(px(16.))
                                .h(px(8.))
                                .rounded(px(4.))
                                .bg(theme.accent_dim),
                        ),
                )
                .child(
                    div()
                        .text_size(px(9.))
                        .text_color(theme.fg_tertiary)
                        .child(label),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w_full()
                        .h(px(22.))
                        .rounded(px(3.))
                        .bg(theme.seek_track)
                        .text_size(px(9.))
                        .text_color(theme.fg_secondary)
                        .child(format!("{value} dB")),
                ),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(8.))
        .child(collapse_header(theme, "Close Equalizer", cx))
        .child(columns)
}
