use gpui::{prelude::*, *};

use super::icon::icon;
use crate::theme::Theme;

const HEIGHT: Pixels = px(54.);

/// Transport controls, seek bar and volume at the bottom of the window.
/// The seek position and times are placeholders until playback is wired up.
pub fn controls(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(20.))
        .w_full()
        .h(HEIGHT)
        .px(px(20.))
        .py(px(11.))
        .bg(theme.controls_background)
        .child(transport(theme))
        .child(seek_bar(theme))
        .child(volume_and_extras(theme))
}

fn transport(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_none()
        .child(icon("prev", px(24.), theme.fg_primary))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(54.))
                .h(px(28.))
                .rounded(px(6.))
                .bg(theme.accent)
                .child(icon("play", px(24.), theme.accent_text)),
        )
        .child(icon("next", px(24.), theme.fg_primary))
}

fn seek_bar(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_1()
        .min_w_0()
        .child(time_label(theme, "00:02:10"))
        .child(
            div()
                .relative()
                .flex_1()
                .h(px(28.))
                .rounded(px(6.))
                .bg(theme.seek_track)
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(px(2.))
                        .h(px(24.))
                        .w(relative(0.3))
                        .rounded(px(4.))
                        .bg(theme.seek_played),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(relative(0.3))
                        .h(px(24.))
                        .w(px(8.))
                        .rounded(px(4.))
                        .bg(theme.accent),
                ),
        )
        .child(time_label(theme, "00:25:40"))
}

fn time_label(theme: &Theme, text: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(76.))
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(text)
}

fn volume_and_extras(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_none()
        .child(icon("volume", px(24.), theme.fg_primary))
        .child(volume_slider(theme))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .ml(px(8.))
                .child(icon("ctl-audio", px(24.), theme.fg_primary))
                .child(icon("ctl-subtitles", px(24.), theme.fg_primary))
                .child(
                    div()
                        .id("open-settings")
                        .cursor_pointer()
                        .on_click(|_, _, cx| crate::settings::open_window(cx))
                        .child(icon("ctl-settings", px(24.), theme.fg_primary)),
                )
                .child(icon("ctl-queue", px(24.), theme.fg_primary)),
        )
}

fn volume_slider(theme: &Theme) -> impl IntoElement {
    div()
        .relative()
        .w(px(88.))
        .h(px(6.))
        .rounded(px(3.))
        .bg(theme.seek_track)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(0.5))
                .rounded(px(3.))
                .bg(theme.volume_fill),
        )
}
