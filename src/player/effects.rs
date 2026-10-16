//! The expandable effect sections in the quick-settings panel: the video
//! essential sliders and the audio equalizer.
//!
//! Built from exported PNGs. Values are fixed until playback is wired up.

use gpui::{prelude::*, *};

use std::rc::Rc;

use super::{PlayerView, icon::icon};
use crate::{engine, theme::Theme};

/// Which expandable section is open, if any.
#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    Equalizer,
    Essential,
}

/// A slider drawn with the design's track, fill and thumb. `fraction` places
/// the thumb from 0.0 (left) to 1.0 (right).
pub(super) fn bar(theme: &Theme, fraction: f32) -> impl IntoElement {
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

/// An Essential slider that sets its video adjustment when pressed or dragged.
pub(crate) fn adjust_row<T: 'static>(
    theme: &Theme,
    cx: &Context<T>,
    index: usize,
    label: &'static str,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(14.))
        .py(px(8.))
        .child(div().text_sm().text_color(theme.fg_tertiary).child(label))
        .child(adjust_bar(theme, cx, index, false))
}

/// The slider of an Essential video adjustment, without its label. The settings
/// pages draw it as their own slider.
pub(crate) fn adjust_bar<T: 'static>(
    theme: &Theme,
    cx: &Context<T>,
    index: usize,
    settings: bool,
) -> impl IntoElement {
    let fraction = engine::adjustment(cx, index);
    let bounds = engine::adjust_bounds(cx, index).unwrap_or_default();
    let measured = Rc::clone(&bounds);
    let pressed = Rc::clone(&bounds);
    let dragged = Rc::clone(&bounds);

    div()
        .relative()
        .w_full()
        .cursor_pointer()
        // Records the slider's bounds each frame, for the handlers.
        .child(
            canvas(
                move |bounds, _, _| measured.set(Some(bounds)),
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(if settings {
            crate::settings::slider::track(theme, fraction).into_any_element()
        } else {
            bar(theme, fraction).into_any_element()
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_, event: &MouseDownEvent, _, cx| {
                if let Some(bounds) = pressed.get() {
                    engine::set_adjustment(cx, index, fraction_at(event.position.x, bounds));
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(cx.listener(move |_, event: &MouseMoveEvent, _, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && let Some(bounds) = dragged.get()
            {
                engine::set_adjustment(cx, index, fraction_at(event.position.x, bounds));
                cx.notify();
            }
        }))
}

/// The position along a slider for a pointer x, from 0.0 to 1.0.
fn fraction_at(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0)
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
        .child(adjust_row(theme, cx, 0, "Hue"))
        .child(adjust_row(theme, cx, 1, "Brightness"))
        .child(adjust_row(theme, cx, 2, "Contrast"))
        .child(adjust_row(theme, cx, 3, "Saturation"))
        .child(adjust_row(theme, cx, 4, "Gamma"))
        .child(slider_row(theme, "Sharpen Sigma", "", 0.0))
        .child(slider_row(theme, "Banding Removal Radius", "", 0.5))
        .child(slider_row(theme, "Film Grain Variance", "", 0.2))
}

/// The audio equalizer: a preamp and ten bands, each a vertical slider with
/// its value underneath. Shown when "Expand Settings" is pressed.
/// The equalizer: a slider for the preamp and for each band. Dragging a slider
/// sets its gain, from -20 to 20 dB.
pub fn equalizer(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    const TRACK: f32 = 150.;

    let mut columns = div().flex().w_full().gap(px(2.)).px(px(8.));
    for (index, band) in engine::bands(cx).into_iter().enumerate() {
        let fraction = (band.gain + 20.0) / 40.0;
        let bounds = engine::band_bounds(cx, index).unwrap_or_default();
        let measured = Rc::clone(&bounds);
        let pressed = Rc::clone(&bounds);
        let dragged = Rc::clone(&bounds);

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
                        .cursor_pointer()
                        // Records the slider's bounds each frame, for the handlers.
                        .child(
                            canvas(
                                move |bounds, _, _| measured.set(Some(bounds)),
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .size_full(),
                        )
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
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_, event: &MouseDownEvent, _, cx| {
                                if let Some(bounds) = pressed.get() {
                                    engine::set_band(cx, index, gain_at(event.position.y, bounds));
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_move(cx.listener(move |_, event: &MouseMoveEvent, _, cx| {
                            if event.pressed_button == Some(MouseButton::Left)
                                && let Some(bounds) = dragged.get()
                            {
                                engine::set_band(cx, index, gain_at(event.position.y, bounds));
                                cx.notify();
                            }
                        })),
                )
                .child(
                    div()
                        .text_size(px(9.))
                        .text_color(theme.fg_tertiary)
                        .child(band.label),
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
                        .child(format!("{:.1} dB", band.gain)),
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

/// The gain for a pointer height over a slider, from -20 to 20 dB.
fn gain_at(y: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let fraction = ((bounds.bottom() - y) / bounds.size.height).clamp(0.0, 1.0);
    -20.0 + 40.0 * fraction
}
