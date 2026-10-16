use std::sync::{Arc, LazyLock};

use gpui::{prelude::*, *};

use super::{
    PlayerView,
    controls::Names,
    customize::DragPreview,
    icon::icon,
    layout::{self, Control, Dragged, Layout},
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

/// What the top bar is drawn with. Controls that the layout has moved to the
/// bottom bar are left out. While customizing, the rest are outlined and can be
/// dragged down onto the bottom bar.
pub struct Bar<'a> {
    pub layout: &'a Layout,
    pub customizing: bool,
    /// The browser is open, with its own navigation in place of these controls.
    pub browsing: bool,
    pub names: &'a Names,
}

impl Bar<'_> {
    fn shows(&self, control: Control) -> bool {
        if self.browsing && matches!(control, Control::SidebarToggle | Control::Location) {
            return false;
        }
        !self.layout.contains(control)
    }

    /// Wraps a control so it can be dragged while customizing.
    fn movable(&self, theme: &Theme, control: Control, item: impl IntoElement) -> AnyElement {
        if !self.customizing {
            return item.into_any_element();
        }
        let label = layout::label_of(control);
        div()
            .id(label)
            .rounded(px(2.))
            .border_1()
            .border_dashed()
            .border_color(theme.border)
            .cursor_pointer()
            .on_drag(
                Dragged {
                    control,
                    from: None,
                },
                move |_, _, _, cx| cx.new(|_| DragPreview(label.to_string())),
            )
            .child(item)
            .into_any_element()
    }
}

/// The player's title strip. It doubles as the window's drag handle, so the
/// native caption is hidden and the window controls live here.
pub fn top_bar(theme: &Theme, bar: &Bar, cx: &Context<PlayerView>) -> impl IntoElement {
    let title = div()
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(bar.names.title.clone());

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
        .child(left_group(theme, bar, cx))
        .child(if bar.shows(Control::Title) {
            bar.movable(theme, Control::Title, title)
        } else {
            div().into_any_element()
        })
        .child(window_controls(theme, bar))
}

fn left_group(theme: &Theme, bar: &Bar, cx: &Context<PlayerView>) -> impl IntoElement {
    let customizing = bar.customizing;
    let mut group = div()
        .flex()
        .items_center()
        .gap(px(7.))
        .w(px(300.))
        .child(div().px(px(7.)).child(img(APP_LOGO.clone()).size(px(24.))));

    if bar.shows(Control::Menu) {
        let menu = div()
            .id("app-menu")
            .cursor_pointer()
            .child(icon("more", px(24.), theme.fg_secondary))
            .when(!customizing, |menu| {
                menu.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.menu = Some(Opened {
                            kind: Kind::App,
                            position: event.position,
                        });
                        cx.notify();
                    }),
                )
            });
        group = group.child(bar.movable(theme, Control::Menu, menu));
    }
    if bar.shows(Control::SidebarToggle) {
        group = group.child(bar.movable(
            theme,
            Control::SidebarToggle,
            sidebar_toggle(theme, customizing, cx),
        ));
    }
    if bar.shows(Control::Location) {
        group = group.child(icon("divider", px(24.), theme.border)).child(
            bar.movable(
                theme,
                Control::Location,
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
                            .child(bar.names.location.clone()),
                    ),
            ),
        );
    }
    group
}

fn window_controls(theme: &Theme, bar: &Bar) -> impl IntoElement {
    let mut controls = div()
        .flex()
        .items_center()
        .justify_end()
        .w(px(300.))
        .child(window_button(theme, "win-minimize", WindowControlArea::Min))
        .child(window_button(theme, "win-maximize", WindowControlArea::Max));

    if bar.shows(Control::Fullscreen) {
        controls = controls.child(
            bar.movable(
                theme,
                Control::Fullscreen,
                div()
                    .id("fullscreen")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(40.))
                    .h(px(40.))
                    .hover(|style| style.bg(theme.hover))
                    .when(!bar.customizing, |button| {
                        button.on_click(|_, window, _| window.toggle_fullscreen())
                    })
                    .child(icon("win-fullscreen", px(24.), theme.fg_secondary)),
            ),
        );
    }
    controls.child(window_button(theme, "win-close", WindowControlArea::Close))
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
fn sidebar_toggle(theme: &Theme, customizing: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .cursor_pointer()
        .text_size(px(18.))
        .text_color(theme.fg_secondary)
        .child(icon("sidebar-toggle", px(20.), theme.fg_secondary))
        .when(!customizing, |toggle| {
            toggle.on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.sidebar_open = !this.sidebar_open;
                    cx.notify();
                }),
            )
        })
}
