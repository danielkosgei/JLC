//! The Customize Player overlay, from the `Player - customize` frames. It sits
//! over the video, with the real bottom bar showing below it as outlined zones.
//! Drag a control from the palette onto a zone to place it. Drag one within a
//! zone to reorder it, or off the bar and onto the overlay to remove it. Controls
//! whose feature is not built yet are greyed out and cannot be dragged.

use gpui::{prelude::*, *};

use super::{
    PlayerView,
    icon::icon,
    layout::{self, Dragged, Layout, PALETTE},
};
use crate::theme::Theme;

/// The preview that follows the pointer while a control is dragged.
pub struct DragPreview(pub String);

impl Render for DragPreview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::theme::ActiveTheme;
        let theme = cx.theme();
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(theme.settings_option)
            .text_sm()
            .text_color(theme.fg_bright)
            .child(self.0.clone())
    }
}

/// The dialog over the video area, with the draft layout being edited.
pub fn overlay(theme: &Theme, draft: &Layout, cx: &Context<PlayerView>) -> impl IntoElement {
    let changed = *draft != layout::current(cx);

    let mut grid = div().flex().flex_wrap().w_full().px(px(8.)).py(px(12.));
    for entry in PALETTE {
        // A control that can be on the bar only once leaves the palette while it is placed.
        if let Some(control) = entry.control
            && !control.repeatable()
            && draft.contains(control)
        {
            continue;
        }
        let color = if entry.control.is_some() {
            theme.fg_secondary
        } else {
            theme.fg_disabled
        };
        let mut tile = div()
            .id(entry.label)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .w(px(110.))
            .h(px(94.))
            .pt(px(8.))
            .text_size(px(12.))
            .text_color(color)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(32.))
                    .rounded(px(3.))
                    .border_1()
                    .border_dashed()
                    .border_color(theme.border)
                    .child(if entry.icon.is_empty() {
                        div().into_any_element()
                    } else {
                        icon(entry.icon, px(24.), color).into_any_element()
                    }),
            )
            .child(div().w(px(80.)).text_center().child(entry.label));
        if let Some(control) = entry.control {
            let label = entry.label;
            tile = tile.cursor_pointer().on_drag(
                Dragged {
                    control,
                    from: None,
                },
                move |_, _, _, cx| cx.new(|_| DragPreview(label.to_string())),
            );
        }
        grid = grid.child(tile);
    }

    let save_background = if changed {
        theme.seek_played
    } else {
        theme.settings_option
    };
    let save_text = if changed {
        theme.accent
    } else {
        theme.fg_disabled
    };

    let dialog = div()
        .id("customize-dialog")
        .flex()
        .flex_col()
        .w(px(1048.))
        .max_w_full()
        .max_h_full()
        .overflow_hidden()
        .rounded(px(theme.shapes.panel_radius))
        .bg(theme.sidebar_background)
        .shadow(vec![BoxShadow {
            color: rgba(0x00000075).into(),
            offset: point(px(0.), px(8.)),
            blur_radius: px(15.),
            spread_radius: px(0.),
            inset: false,
        }])
        // Dropping a control from the bar onto the dialog takes it off the bar.
        .on_drop(cx.listener(|this, dragged: &Dragged, _, cx| {
            if let Some(draft) = this.customizing.as_mut() {
                draft.take(dragged);
                cx.notify();
            }
        }))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(50.))
                .px(px(20.))
                .rounded_t(px(theme.shapes.panel_radius))
                .bg(theme.settings_header)
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_secondary)
                        .child("Customize Player"),
                )
                .child(
                    div()
                        .id("customize-close")
                        .cursor_pointer()
                        .child(icon("settings-close", px(24.), theme.fg_secondary))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.customizing = None;
                            cx.notify();
                        })),
                ),
        )
        .child(
            div()
                .px(px(20.))
                .py(px(14.))
                .bg(theme.settings_header)
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(
                    "Drag items around and out of the box below to re-order them. \
                     Drag items into the box to remove them from the player.",
                ),
        )
        .child(grid)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(20.))
                .py(px(20.))
                .child(
                    div()
                        .id("customize-cancel")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(100.))
                        .h(px(32.))
                        .rounded(px(6.))
                        .bg(theme.controls_background)
                        .cursor_pointer()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.fg_secondary)
                        .child("Cancel")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.customizing = None;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id("customize-save")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(100.))
                        .h(px(32.))
                        .rounded(px(6.))
                        .bg(save_background)
                        .cursor_pointer()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(save_text)
                        .child("Save")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(draft) = this.customizing.take() {
                                layout::save(cx, draft);
                            }
                            cx.notify();
                        })),
                ),
        );

    // Dim the video area, and leave the bars clear so the zones can be reached.
    div()
        .absolute()
        .top(px(theme.sizes.title_bar_height))
        .left_0()
        .right_0()
        .bottom(px(
            theme.sizes.seek_row_height + theme.sizes.controls_row_height
        ))
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.))
        .bg(rgba(0x00000099))
        .occlude()
        .child(dialog)
}
