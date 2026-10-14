use gpui::{prelude::*, *};

use super::icon::icon;
use crate::theme::Theme;

const RAIL_WIDTH: Pixels = px(50.);
const PANEL_WIDTH: Pixels = px(377.);

/// Icon rail on the left, plus the Playlists panel next to it.
pub fn sidebar(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .h_full()
        .child(rail(theme))
        .child(panel(theme))
}

fn rail(theme: &Theme) -> impl IntoElement {
    // The playlist entry is the active one in the design.
    let items = [
        ("rail-home", false),
        ("rail-media", false),
        ("rail-music", false),
        ("rail-stream", false),
        ("rail-playlist", true),
        ("rail-history", false),
        ("rail-add", false),
    ];

    let hover = theme.hover;
    let accent = theme.accent;
    let inactive = theme.fg_secondary;

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(14.))
        .w(RAIL_WIDTH)
        .h_full()
        .py(px(8.))
        .bg(theme.rail_background)
        .children(items.into_iter().map(move |(name, active)| {
            let color = if active { accent } else { inactive };
            div()
                .flex()
                .items_center()
                .justify_center()
                .p(px(4.))
                .rounded(px(4.))
                .hover(move |style| style.bg(hover))
                .child(icon(name, px(24.), color))
        }))
}

fn panel(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(PANEL_WIDTH)
        .h_full()
        .gap(px(17.))
        .p(px(20.))
        .bg(theme.sidebar_background)
        .child(header(theme))
        .child(sub_header(theme))
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(playlist_list(theme))
}

fn header(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(icon("arrow-left", px(24.), theme.fg_secondary))
                .child(icon("arrow-right", px(24.), theme.fg_secondary).opacity(0.3)),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(16.))
                .text_color(theme.fg_secondary)
                .child("Playlists"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(icon("header-more", px(24.), theme.fg_secondary))
                .child(icon("header-open", px(24.), theme.fg_secondary)),
        )
}

fn sub_header(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(24.))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child("2 items"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(icon("sidebar-sort", px(24.), theme.fg_secondary))
                .child(icon("sidebar-view", px(24.), theme.fg_secondary))
                .child(icon("sidebar-search", px(24.), theme.fg_secondary)),
        )
}

fn playlist_list(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .w_full()
        .child(list_row(
            theme,
            icon("plus", px(24.), theme.fg_tertiary),
            "Create playlist",
            theme.fg_tertiary,
        ))
        .child(list_row(
            theme,
            icon("rail-playlist", px(24.), theme.fg_primary),
            "Cool Songs",
            theme.fg_primary,
        ))
        .child(list_row(
            theme,
            icon("rail-playlist", px(24.), theme.fg_primary),
            "Anime to Watch",
            theme.fg_primary,
        ))
}

fn list_row(
    theme: &Theme,
    leading: impl IntoElement,
    label: &'static str,
    color: Hsla,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .h(px(32.))
        .px(px(8.))
        .rounded(px(4.))
        .hover(|style| style.bg(theme.hover))
        .child(leading)
        .child(div().text_sm().text_color(color).child(label))
}
