//! Sliders shared by the settings pages. Most are read-only for now. A stop
//! slider picks one of a fixed set of values, by clicking or dragging along it.

use std::{cell::Cell, rc::Rc};

use gpui::{prelude::*, *};

use crate::theme::Theme;

/// A slider with one stop per label. `index` is the stop shown, and `set` runs
/// with the stop picked by a click or a drag.
pub fn stop_slider(
    theme: &Theme,
    index: usize,
    labels: &'static [&'static str],
    set: fn(usize),
) -> impl IntoElement {
    let last = labels.len().saturating_sub(1).max(1);
    let fraction = index.min(last) as f32 / last as f32;
    // Where the track was last painted, so the pointer can be turned into a stop.
    let measured: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
    let for_paint = measured.clone();
    let for_press = measured.clone();
    let for_drag = measured;

    let pick = move |x: Pixels, bounds: Bounds<Pixels>, window: &mut Window| {
        let fraction = ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        set((fraction * last as f32).round() as usize);
        window.refresh();
    };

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
        .child(
            div()
                .relative()
                .w_full()
                .cursor_pointer()
                .child(
                    canvas(
                        move |bounds, _, _| for_paint.set(Some(bounds)),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(track(theme, fraction))
                .on_mouse_down(MouseButton::Left, move |event, window, _| {
                    if let Some(bounds) = for_press.get() {
                        pick(event.position.x, bounds, window);
                    }
                })
                .on_mouse_move(move |event, window, _| {
                    if event.pressed_button == Some(MouseButton::Left)
                        && let Some(bounds) = for_drag.get()
                    {
                        pick(event.position.x, bounds, window);
                    }
                }),
        )
        .child(label_row)
}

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
