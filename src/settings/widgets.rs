//! Controls shared by the settings pages.

use gpui::{prelude::*, *};

use crate::{player::icon::icon, theme::Theme};

/// A page section: a heading followed by its rows.
pub fn section(theme: &Theme, title: &'static str) -> Div {
    div().flex().flex_col().w_full().child(
        div()
            .py(px(8.))
            .text_size(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.fg_heading)
            .child(title),
    )
}

/// A label on the left and its control on the right.
pub fn row(theme: &Theme, label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .py(px(5.))
        .child(div().text_sm().text_color(theme.fg_secondary).child(label))
        .child(control)
}

/// Like [`row`], with an info icon after the label.
pub fn row_with_info(
    theme: &Theme,
    label: &'static str,
    control: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .py(px(5.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(div().text_sm().text_color(theme.fg_secondary).child(label))
                .child(icon("settings-info", px(18.), theme.fg_tertiary)),
        )
        .child(control)
}

/// A dropdown showing its current value. It does not open yet.
pub fn dropdown(theme: &Theme, value: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .justify_center()
        .w(px(320.))
        .p(px(2.))
        .rounded(px(6.))
        .bg(theme.settings_field)
        .child(
            div()
                .flex()
                .flex_1()
                .items_center()
                .gap(px(10.))
                .h(px(32.))
                .px(px(14.))
                .py(px(2.))
                .rounded(px(4.))
                .bg(theme.settings_option)
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .text_color(theme.fg_secondary)
                        .child(value),
                )
                .child(icon("settings-chevron-down", px(24.), theme.fg_secondary)),
        )
}

/// A row of options with one selected. `on_pick` runs with the index of the option clicked.
pub fn segmented(
    theme: &Theme,
    options: &[&'static str],
    selected: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let mut group = div()
        .flex()
        .items_end()
        .gap(px(2.))
        .w(px(320.))
        .h(px(36.))
        .p(px(2.))
        .rounded(px(6.))
        .bg(theme.settings_field);

    for (index, option) in options.iter().enumerate() {
        let is_selected = index == selected;
        let (background, text) = if is_selected {
            (theme.accent, theme.accent_text)
        } else {
            (theme.settings_option, theme.fg_tertiary)
        };
        let pick = on_pick.clone();
        group = group.child(
            div()
                .id(("segment", index))
                .flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(background)
                .text_sm()
                .text_color(text)
                .cursor_pointer()
                .on_click(move |_, window, cx| pick(index, window, cx))
                .child(*option),
        );
    }
    group
}

/// Colour swatches for the accent colour. The selected one is full strength.
/// `on_pick` runs with the index of the swatch clicked.
pub fn swatches(
    theme: &Theme,
    selected: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let mut group = div()
        .flex()
        .items_end()
        .gap(px(4.))
        .w(px(320.))
        .h(px(36.))
        .p(px(2.))
        .rounded(px(6.))
        .bg(theme.settings_field);

    for (index, color) in theme.accent_swatches.iter().enumerate() {
        let is_selected = index == selected;
        let swatch = div()
            .flex_1()
            .h_full()
            .rounded(px(1.))
            .bg(*color)
            .when(!is_selected, |swatch| swatch.opacity(0.7));

        let pick = on_pick.clone();
        group = group.child(
            div()
                .id(("swatch", index))
                .flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .p(px(6.))
                .rounded(px(4.))
                .cursor_pointer()
                .when(is_selected, |cell| cell.bg(theme.seek_played))
                .on_click(move |_, window, cx| pick(index, window, cx))
                .child(swatch),
        );
    }
    group
}

/// The log file path field. It is empty and not editable yet.
pub fn text_field(theme: &Theme) -> impl IntoElement {
    div()
        .w(px(210.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
}

pub fn browse_button(theme: &Theme) -> impl IntoElement {
    action_button(theme, "Browse")
}

/// A small grey button with semibold text, such as Browse, Clear or Reset.
pub fn action_button(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(100.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.fg_secondary)
        .child(label)
}

/// An ON/OFF switch. `on_click` runs when it is pressed.
pub fn toggle(
    theme: &Theme,
    id: &'static str,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let track_left = if on { px(3.) } else { px(32.) };
    let track_color = if on {
        theme.accent
    } else {
        theme.rail_background
    };
    let knob_left = if on { px(39.) } else { px(3.) };
    let knob_color = if on {
        theme.accent_dim
    } else {
        theme.toggle_off_knob
    };
    let (label, label_left, label_color) = if on {
        ("ON", px(10.), theme.accent_text)
    } else {
        ("OFF", px(34.), theme.fg_tertiary)
    };

    div()
        .id(id)
        .relative()
        .w(px(68.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .absolute()
                .top(px(3.))
                .left(track_left)
                .w(px(33.))
                .h(px(26.))
                .rounded(px(3.))
                .bg(track_color),
        )
        .child(
            div()
                .absolute()
                .top(px(3.))
                .left(knob_left)
                .size(px(26.))
                .rounded(px(3.))
                .bg(knob_color),
        )
        .child(
            div()
                .absolute()
                .top(px(9.))
                .left(label_left)
                .text_size(px(12.))
                .text_color(label_color)
                .child(label),
        )
}

/// A value that steps through `choices` with − and +, and saves the one picked
/// with `set`. The change is saved to the settings, so it does not restart playback.
pub fn pref_cycle(
    theme: &Theme,
    choices: &'static [&'static str],
    current: &str,
    set: fn(&str),
) -> impl IntoElement {
    let index = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0);
    stepper(
        theme,
        choices.as_ptr() as u64,
        choices[index].to_string(),
        move |step, window, _| {
            let next = (index as i32 + step).clamp(0, choices.len() as i32 - 1) as usize;
            set(choices[next]);
            window.refresh();
        },
    )
}

/// A value with a − and a + button either side. `on_change` runs with -1 or +1.
/// `key` tells this stepper's buttons apart from the others on the same page, so
/// each one needs its own. A list of choices can use the address of its slice.
pub fn stepper(
    theme: &Theme,
    key: u64,
    value: String,
    on_change: impl Fn(i32, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let minus = on_change.clone();
    div()
        .flex()
        .items_center()
        .justify_between()
        .w(px(320.))
        .h(px(36.))
        .px(px(4.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .child(step_button(
            theme,
            ("step-minus", key),
            "\u{2212}",
            move |window, cx| minus(-1, window, cx),
        ))
        .child(div().text_sm().text_color(theme.fg_secondary).child(value))
        .child(step_button(
            theme,
            ("step-plus", key),
            "+",
            move |window, cx| on_change(1, window, cx),
        ))
}

fn step_button(
    theme: &Theme,
    (name, key): (&'static str, u64),
    glyph: &'static str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(ElementId::NamedInteger(name.into(), key))
        .flex()
        .items_center()
        .justify_center()
        .w(px(28.))
        .h(px(28.))
        .rounded(px(4.))
        .cursor_pointer()
        .text_size(px(18.))
        .text_color(theme.fg_secondary)
        .hover(|style| style.bg(theme.hover))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(glyph)
}

/// A 210px field showing a folder or file path, cut off when it is too long.
pub fn folder_field(theme: &Theme, folder: &std::path::Path) -> impl IntoElement {
    div()
        .w(px(210.))
        .h(px(36.))
        .px(px(12.))
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(folder.display().to_string())
}

/// A 320px field showing typed text. `active` marks the field being edited, with
/// an accent border.
pub fn typed_field(theme: &Theme, text: String, active: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(320.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(if active {
            theme.accent
        } else {
            theme.rail_background
        })
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(text)
}

/// A 320px field showing a value. It is not editable yet.
pub fn value_field(theme: &Theme, value: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(320.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(value)
}
