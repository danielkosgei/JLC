//! A read-only slider, shared by the settings pages. Dragging is not wired up yet.

use gpui::{prelude::*, *};

use crate::theme::Theme;

/// `fraction` places the thumb along the track (0.0 to 1.0), and `labels`
/// are spread evenly under the track.
pub fn slider(theme: &Theme, fraction: f32, labels: &[&'static str]) -> impl IntoElement {
    let mut label_row = div()
        .flex()
        .justify_between()
        .text_size(px(12.))
        .text_color(theme.fg_tertiary);
    for label in labels {
        label_row = label_row.child(*label);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .w(px(320.))
        .child(track(theme, fraction))
        .child(label_row)
}

/// The track and thumb of a slider, without its labels.
pub fn track(theme: &Theme, fraction: f32) -> impl IntoElement {
    let tick = theme.fg_disabled;

    div()
        .relative()
        .w_full()
        .h(px(28.))
        .p(px(2.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .child(
            div()
                .absolute()
                .top(px(8.))
                .left(px(2.))
                .h(px(12.))
                .w(relative(fraction))
                .rounded(px(4.))
                .bg(theme.seek_played),
        )
        .child(
            div()
                .absolute()
                .top(px(2.))
                .left(relative(fraction))
                .w(px(8.))
                .h(px(24.))
                .rounded(px(4.))
                .bg(theme.accent_dim),
        )
        .child(
            div()
                .absolute()
                .top(px(11.))
                .left(px(10.))
                .right(px(10.))
                .flex()
                .justify_between()
                .children((0..21).map(move |_| div().w(px(1.)).h(px(6.)).bg(tick))),
        )
}
