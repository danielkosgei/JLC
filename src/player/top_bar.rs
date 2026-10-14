use std::sync::{Arc, LazyLock};

use gpui::{prelude::*, *};

use super::{
    PlayerView,
    icon::icon,
    menu::{Kind, Opened},
};
use crate::theme::Theme;

const HEIGHT: Pixels = px(40.);

static APP_LOGO: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Png,
        include_bytes!("../../assets/icons/app-icon-48.png").to_vec(),
    ))
});

/// The player's title strip. It doubles as the window's drag handle, so the
/// native caption is hidden and the window controls live here.
pub fn top_bar(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .w_full()
        .h(HEIGHT)
        .px(px(6.))
        .bg(theme.top_bar_background)
        .window_control_area(WindowControlArea::Drag)
        .child(left_group(theme, cx))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(concat!(env!("APP_NAME"), " Media Player")),
        )
        .child(window_controls(theme))
}

fn left_group(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(7.))
        .w(px(300.))
        .child(div().px(px(7.)).child(img(APP_LOGO.clone()).size(px(24.))))
        .child(
            div()
                .id("app-menu")
                .cursor_pointer()
                .child(icon("more", px(24.), theme.fg_secondary))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.menu = Some(Opened {
                            kind: Kind::App,
                            position: event.position,
                        });
                        cx.notify();
                    }),
                ),
        )
        .child(sidebar_toggle(theme, cx))
        .child(icon("divider", px(24.), theme.border))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .pr(px(4.))
                .child(icon("videos", px(24.), theme.fg_secondary))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_secondary)
                        .child("Videos"),
                ),
        )
}

fn window_controls(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_end()
        .w(px(300.))
        .child(window_button(theme, "win-minimize", WindowControlArea::Min))
        .child(window_button(theme, "win-maximize", WindowControlArea::Max))
        .child(
            div()
                .id("fullscreen")
                .flex()
                .items_center()
                .justify_center()
                .w(px(40.))
                .h_full()
                .hover(|style| style.bg(theme.hover))
                .on_click(|_, window, _| window.toggle_fullscreen())
                .child(icon("win-fullscreen", px(24.), theme.fg_secondary)),
        )
        .child(window_button(theme, "win-close", WindowControlArea::Close))
}

/// Hit-tested by the OS through `window_control_area`, so Windows handles the click.
fn window_button(theme: &Theme, name: &'static str, area: WindowControlArea) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(40.))
        .h_full()
        .window_control_area(area)
        .hover(|style| style.bg(theme.hover))
        .child(icon(name, px(24.), theme.fg_secondary))
}

/// Shows or hides the sidebar.
fn sidebar_toggle(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .cursor_pointer()
        .text_size(px(18.))
        .text_color(theme.fg_secondary)
        .child(icon("sidebar-toggle", px(20.), theme.fg_secondary))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.sidebar_open = !this.sidebar_open;
                cx.notify();
            }),
        )
}
