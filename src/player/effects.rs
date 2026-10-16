//! The expandable effect sections in the quick-settings panel: the video
//! essential sliders and the audio equalizer.
//!
//! Built from exported PNGs. Values are fixed until playback is wired up.

use gpui::{prelude::*, *};

use std::rc::Rc;

use super::{PlayerView, icon::icon};
use crate::{engine, settings::widgets, theme::Theme};

/// Which expandable section is open, if any.
#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    Equalizer,
    Essential,
    Compressor,
    Spatializer,
    Widener,
    Crop,
    Colors,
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
        .gap(px(10.))
        .px(px(14.))
        .py(px(14.))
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
        .gap(px(10.))
        .px(px(14.))
        .py(px(14.))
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
        .mx(px(20.))
        .pb(px(8.))
        .rounded(px(6.))
        .bg(theme.settings_option)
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

/// The equalizer: a row for the preamp and each band, with its gain in a box
/// and a slider under it. Pressing or dragging a slider sets its gain, from -20
/// to 20 dB. Shown when "Expand Settings" is pressed.
pub fn equalizer(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut rows = div()
        .flex()
        .flex_col()
        .mx(px(20.))
        .px(px(16.))
        .pb(px(8.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .child(collapse_header(theme, "Collapse Settings", cx));

    for (index, band) in engine::bands(cx).into_iter().enumerate() {
        let fraction = (band.gain + 20.0) / 40.0;
        let bounds = engine::band_bounds(cx, index).unwrap_or_default();
        let measured = Rc::clone(&bounds);
        let pressed = Rc::clone(&bounds);
        let dragged = Rc::clone(&bounds);

        rows = rows.child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .py(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.fg_tertiary)
                                .child(band.label),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .w(px(136.))
                                .h(px(32.))
                                .px(px(12.))
                                .rounded(px(4.))
                                .bg(theme.seek_track)
                                .text_size(px(12.))
                                .text_color(theme.fg_primary)
                                .child(format!("{:.1} dB", band.gain)),
                        ),
                )
                .child(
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
                        .child(bar(theme, fraction))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_, event: &MouseDownEvent, _, cx| {
                                if let Some(bounds) = pressed.get() {
                                    engine::set_band(cx, index, gain_at(event.position.x, bounds));
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_move(cx.listener(move |_, event: &MouseMoveEvent, _, cx| {
                            if event.pressed_button == Some(MouseButton::Left)
                                && let Some(bounds) = dragged.get()
                            {
                                engine::set_band(cx, index, gain_at(event.position.x, bounds));
                                cx.notify();
                            }
                        })),
                ),
        );
    }
    rows
}

/// The gain for a pointer position along a slider, from -20 to 20 dB.
fn gain_at(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let fraction = ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
    -20.0 + 40.0 * fraction
}

/// One row of a box of sliders: a name, its value, and where the thumb sits.
struct Row {
    label: &'static str,
    value: &'static str,
    fraction: f32,
    /// How many tick marks are drawn along the track.
    ticks: usize,
}

const fn row(label: &'static str, value: &'static str, fraction: f32, ticks: usize) -> Row {
    Row {
        label,
        value,
        fraction,
        ticks,
    }
}

/// A slider track like [`bar`], with tick marks along it.
fn tick_bar(theme: &Theme, fraction: f32, ticks: usize) -> impl IntoElement {
    let mut marks = div()
        .absolute()
        .top(px(4.))
        .left(px(8.))
        .right(px(8.))
        .flex()
        .justify_between();
    for _ in 0..ticks {
        marks = marks.child(div().w(px(1.)).h(px(6.)).bg(theme.fg_disabled));
    }
    div()
        .relative()
        .w_full()
        .child(bar(theme, fraction))
        .when(ticks > 0, |track| track.child(marks))
}

/// The box an open section sits in: a "Collapse Settings" header over its rows.
fn open_box(theme: &Theme, cx: &Context<PlayerView>) -> Div {
    div()
        .flex()
        .flex_col()
        .mx(px(20.))
        .pb(px(8.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .child(collapse_header(theme, "Collapse Settings", cx))
}

/// A box of labelled sliders with their values on the right.
fn slider_box(theme: &Theme, rows: &[Row], cx: &Context<PlayerView>) -> Div {
    let mut open = open_box(theme, cx);
    for item in rows {
        open = open.child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .px(px(16.))
                .py(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_sm()
                        .text_color(theme.fg_tertiary)
                        .child(item.label)
                        .child(item.value),
                )
                .child(tick_bar(theme, item.fraction, item.ticks)),
        );
    }
    open
}

/// The compressor's settings.
pub fn compressor(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    slider_box(
        theme,
        &[
            row("FM5 / Peak", "0.2", 0.15, 0),
            row("Attack", "25.0 ms", 0.085, 0),
            row("Release", "100.0 ms", 0.165, 0),
            row("Threshold", "-11.0 dB", 0.62, 0),
            row("Ratio", "4.0 : 1", 0.31, 0),
            row("Knee Radius", "5.0 dB", 0.49, 0),
            row("Makeup Gain", "7.0 dB", 0.33, 0),
        ],
        cx,
    )
}

/// The spatializer's settings.
pub fn spatializer(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    slider_box(
        theme,
        &[
            row("Size", "8.0", 0.72, 8),
            row("Width", "10.0", 0.98, 8),
            row("Wet", "4.0", 0.40, 8),
            row("Dry", "5.0", 0.50, 8),
            row("Damp", "5.0", 0.50, 8),
        ],
        cx,
    )
}

/// The stereo widener's settings.
pub fn widener(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    slider_box(
        theme,
        &[
            row("Delay Time", "20.0 ms", 0.27, 0),
            row("Feedback Gain", "0.2 %", 0.23, 7),
            row("Crossfeed", "0.3 %", 0.38, 7),
            row("Dry Mix", "0.8 %", 0.80, 7),
        ],
        cx,
    )
}

/// A pixel value box of the crop settings: its side, a number, and "px".
fn crop_field(theme: &Theme, side: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .flex_1()
        .h(px(32.))
        .px(px(12.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .text_sm()
        .child(div().w(px(56.)).text_color(theme.fg_tertiary).child(side))
        .child(div().text_color(theme.fg_primary).child("0"))
        .child(div().pl(px(4.)).text_color(theme.fg_disabled).child("px"))
}

/// The crop settings: how many pixels to cut from each side.
pub fn crop(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    let pair = |first: &'static str, second: &'static str| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(crop_field(theme, first))
            .child(crop_field(theme, second))
            .child(icon("link", px(24.), theme.fg_secondary))
    };
    open_box(theme, cx).child(
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(16.))
            .pt(px(4.))
            .pb(px(8.))
            .child(pair("Top", "Bottom"))
            .child(pair("Left", "Right")),
    )
}

/// A name with an on/off switch beside it.
fn switch_row(theme: &Theme, id: &'static str, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(48.))
        .px(px(16.))
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child(label)
        .child(widgets::toggle(theme, id, false, |_, _, _| {}))
}

/// A colour value, with its swatch, and a switch.
fn colour_row(theme: &Theme, id: &'static str, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(56.))
        .px(px(16.))
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child(label)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .w(px(116.))
                        .h(px(36.))
                        .px(px(12.))
                        .rounded(px(6.))
                        .bg(theme.seek_track)
                        .text_color(theme.fg_primary)
                        .child("#FF0000")
                        .child(div().size(px(20.)).rounded(px(3.)).bg(rgb(0xff0000))),
                )
                .child(widgets::toggle(theme, id, false, |_, _, _| {})),
        )
}

/// A slider with its name above it, drawn in grey while its filter is off.
fn grey_slider(theme: &Theme, label: &'static str, fraction: f32) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .px(px(16.))
        .py(px(10.))
        .child(div().text_sm().text_color(theme.fg_tertiary).child(label))
        .child(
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
                        .bg(theme.settings_option),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(-5.))
                        .left(relative(fraction))
                        .w(px(8.))
                        .h(px(24.))
                        .rounded(px(4.))
                        .bg(theme.fg_disabled),
                ),
        )
}

/// A rule between the groups of the colour settings.
fn rule(theme: &Theme) -> impl IntoElement {
    div().h(px(1.)).w_full().bg(theme.divider)
}

/// The colour settings: extraction, negate, posterize, gradient and sepia.
pub fn colors(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    open_box(theme, cx)
        .child(colour_row(theme, "colour-extraction", "Color Extraction"))
        .child(rule(theme))
        .child(colour_row(theme, "colour-threshold", "Color Threshold"))
        .child(grey_slider(theme, "Saturation", 0.2))
        .child(grey_slider(theme, "Similarity", 0.2))
        .child(rule(theme))
        .child(switch_row(theme, "negate-colours", "Negate Colors"))
        .child(switch_row(theme, "posterize", "Posterize"))
        .child(rule(theme))
        .child(switch_row(theme, "gradient", "Gradient"))
        .child(
            div().px(px(16.)).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(46.))
                    .px(px(16.))
                    .rounded(px(6.))
                    .bg(theme.settings_option)
                    .border_1()
                    .border_color(theme.divider)
                    .text_sm()
                    .text_color(theme.fg_primary)
                    .child("Gradient")
                    .child(icon("settings-chevron-down", px(18.), theme.fg_secondary)),
            ),
        )
        .child(switch_row(theme, "colour-mode", "Color"))
        .child(switch_row(theme, "cartoon", "Cartoon"))
        .child(rule(theme))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .px(px(16.))
                .py(px(10.))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_tertiary)
                        .child("Sepia Intensity"),
                )
                .child(tick_bar(theme, 0.33, 1)),
        )
}

/// The pitch slider of the audio filters: a track with three marks, set at
/// 4 semitones.
pub fn pitch_slider(theme: &Theme) -> impl IntoElement {
    tick_bar(theme, 0.71, 3)
}
