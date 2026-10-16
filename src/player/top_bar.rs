use std::sync::{Arc, LazyLock};

use gpui::{prelude::*, *};

use super::{
    PlayerView, caption,
    controls::Names,
    customize::DragPreview,
    icon::icon,
    layout::{self, Control, Dragged, Layout},
    menu::{Kind, Opened},
};
use crate::theme::Theme;

/// The native caption height on Windows, which the title bar matches.
pub const HEIGHT: Pixels = px(32.);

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
            .occlude()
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

    let row = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .w_full()
        .h(HEIGHT)
        .pl(px(6.))
        .bg(theme.top_bar_background)
        .child(left_group(theme, bar, cx))
        .child(if bar.shows(Control::Title) {
            bar.movable(theme, Control::Title, title)
        } else {
            div().into_any_element()
        })
        .child(window_controls());

    if cfg!(target_os = "windows") {
        // Windows drags, snaps and maximizes from the drag region the workspace
        // lays over this bar. The bar's own controls block it, so they still click.
        row
    } else {
        // Elsewhere the app moves the window: a drag, a double-click to maximize,
        // and a right-click for the system menu.
        row.on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        })
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            window.show_window_menu(event.position);
        })
    }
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
            .occlude()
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

/// The minimize, maximize and close buttons, from the template.
fn window_controls() -> impl IntoElement {
    div().flex_none().h_full().child(caption::WindowControls)
}

/// Shows or hides the sidebar.
fn sidebar_toggle(theme: &Theme, customizing: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .occlude()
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
