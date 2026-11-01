//! Confirmation and error dialogs. They open in their own small window, and only
//! when "Show confirmation and error dialogs" is on. Otherwise a confirmed action
//! runs straight away, and an error is only shown in the player.

use gpui::{prelude::*, *};

use crate::{
    prefs,
    theme::{ActiveTheme, Theme},
};

const ALERT_SIZE: Size<Pixels> = size(px(440.), px(200.));

/// Asks before `action` runs. With the dialogs off, `action` runs at once.
pub fn confirm(
    cx: &mut App,
    title: &'static str,
    message: &'static str,
    label: &'static str,
    action: impl FnOnce(&mut App) + 'static,
) {
    if !prefs::show_dialogs() {
        action(cx);
        return;
    }
    open(cx, title, message.into(), Some((label, Box::new(action))));
}

/// Shows an error. With the dialogs off, nothing opens and the player's own
/// message is the only report.
pub fn error(cx: &mut App, title: &'static str, message: String) {
    if !prefs::show_dialogs() {
        return;
    }
    open(cx, title, message, None);
}

type Action = Box<dyn FnOnce(&mut App)>;

fn open(
    cx: &mut App,
    title: &'static str,
    message: String,
    confirm: Option<(&'static str, Action)>,
) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None, ALERT_SIZE, cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    };

    cx.open_window(options, move |_, cx| {
        cx.new(|_| AlertView {
            title,
            message,
            confirm,
        })
    })
    .expect("failed to open alert");
}

struct AlertView {
    title: &'static str,
    message: String,
    /// The button that runs an action, and the action. Errors have none.
    confirm: Option<(&'static str, Action)>,
}

impl Render for AlertView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme: &Theme = cx.theme();
        let mut buttons = div().flex().justify_end().gap(px(8.)).mt_auto();

        match self.confirm.as_ref().map(|(label, _)| *label) {
            Some(label) => {
                buttons = buttons
                    .child(button(theme, "alert-cancel", "Cancel", false).on_click(
                        cx.listener(|_, _: &ClickEvent, window, _| window.remove_window()),
                    ))
                    .child(
                        button(theme, "alert-confirm", label, true).on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| {
                                if let Some((_, action)) = this.confirm.take() {
                                    action(cx);
                                }
                                window.remove_window();
                            },
                        )),
                    );
            }
            None => {
                buttons =
                    buttons.child(button(theme, "alert-ok", "OK", true).on_click(
                        cx.listener(|_, _: &ClickEvent, window, _| window.remove_window()),
                    ));
            }
        }

        div()
            .flex()
            .flex_col()
            .size_full()
            .gap(px(12.))
            .p(px(20.))
            .bg(theme.sidebar_background)
            .text_color(theme.fg_primary)
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.fg_bright)
                    .child(self.title),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.fg_secondary)
                    .child(self.message.clone()),
            )
            .child(buttons)
    }
}

fn button(theme: &Theme, id: &'static str, label: &'static str, primary: bool) -> Stateful<Div> {
    let (background, text) = if primary {
        (theme.accent, theme.accent_text)
    } else {
        (theme.controls_background, theme.fg_secondary)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(100.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(background)
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(text)
        .cursor_pointer()
        .child(label)
}
