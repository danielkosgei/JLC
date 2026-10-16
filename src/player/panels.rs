//! The panels that open from the controls bar: the track panel (video, audio,
//! subtitles), the queue panel (queue, bookmarks, chapters), and the
//! quick-settings panel (playback, video, audio, subtitles).
//!
//! Built from exported PNGs. Values are fixed until playback is wired up.

use gpui::{prelude::*, *};

use std::rc::Rc;

use super::{
    PlayerView,
    effects::{self, Effect},
    icon::icon,
};
use crate::{
    settings::{slider::slider, widgets},
    theme::Theme,
};

/// Space between the panel's bottom edge and the top of the controls bar.
/// The gap between a panel and the bars around it.
/// The top bar's height, which a panel stays below.

#[derive(Clone, Copy, PartialEq)]
pub enum Panel {
    Track(Track),
    Queue(Queue),
    Settings(Settings),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Track {
    Video,
    Audio,
    Subtitles,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Queue {
    Items,
    Bookmarks,
    Chapters,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Settings {
    Playback,
    Video,
    Audio,
    Subtitles,
}

/// A dropdown in the quick-settings panel whose option list can be open.
#[derive(Clone, Copy, PartialEq)]
pub enum Select {
    Visualizer,
    Hdr,
    Preset,
    EqPreset,
}

const VISUALIZER: &[&str] = &["Disabled", "Spectometer", "Scope", "Spectrum", "Waveform"];
const HDR: &[&str] = &["Auto", "Off", "HDR10", "HDR10+", "Dolby Vision", "HLG"];
const PRESETS: &[&str] = &[
    "New Preset",
    "Custom Preset 01",
    "Custom Preset 02",
    "Anime",
    "Loud and then Quiet Movies",
    "Default Preset",
];
const EQ_PRESETS: &[&str] = &[
    "None",
    "Flat",
    "Classical",
    "Club",
    "Dance",
    "Full base",
    "Full base & treble",
    "Full treble",
];

/// A dropdown that opens its option list below it. Picking an option closes
/// the list. The chosen value is shown as given, since playback is not wired.
#[allow(clippy::too_many_arguments)]
fn select_control(
    theme: &Theme,
    which: Select,
    value: &'static str,
    options: &'static [&'static str],
    selected: usize,
    width: Pixels,
    open: Option<Select>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let trigger = div()
        .id(match which {
            Select::Visualizer => "select-visualizer",
            Select::Hdr => "select-hdr",
            Select::Preset => "select-preset",
            Select::EqPreset => "select-eq-preset",
        })
        .cursor_pointer()
        .child(select(theme, value, width))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.open_select = if this.open_select == Some(which) {
                None
            } else {
                Some(which)
            };
            cx.notify();
        }));

    let mut column = div().flex().flex_col().gap(px(4.)).child(trigger);
    if open == Some(which) {
        column = column.child(option_list(theme, options, selected, width, cx));
    }
    column
}

fn option_list(
    theme: &Theme,
    options: &'static [&'static str],
    selected: usize,
    width: Pixels,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let mut list = div()
        .flex()
        .flex_col()
        .w(width)
        .p(px(4.))
        .rounded(px(6.))
        .bg(theme.settings_option);

    for (index, option) in options.iter().enumerate() {
        let is_selected = index == selected;
        let mut row = div()
            .id(*option)
            .flex()
            .items_center()
            .justify_between()
            .h(px(36.))
            .px(px(12.))
            .rounded(px(4.))
            .cursor_pointer()
            .text_sm()
            .text_color(theme.fg_secondary)
            .hover(|style| style.bg(theme.settings_nav_selected))
            .child(*option)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.open_select = None;
                cx.notify();
            }));
        if is_selected {
            row = row
                .bg(theme.settings_nav_selected)
                .child(icon("check", px(16.), theme.accent));
        }
        list = list.child(row);
    }
    list
}

/// The panel a bar button opens, or closes if it is already open.
pub fn toggle(current: Option<Panel>, target: Panel) -> Option<Panel> {
    if current == Some(target) {
        None
    } else {
        Some(target)
    }
}

/// A tab's icon: an exported icon, or a text glyph if there is no export.
#[derive(Clone, Copy)]
enum Mark {
    Svg(&'static str),
}

#[allow(clippy::too_many_arguments)]
pub fn panel(
    theme: &Theme,
    panel: Panel,
    timeline: bool,
    effect: Option<Effect>,
    open_select: Option<Select>,
    tracks: &crate::engine::Tracks,
    queue_items: &[std::path::PathBuf],
    bar_height: Pixels,
    window_height: Pixels,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let mut root = div()
        .absolute()
        .right(px(theme.sizes.panel_gap))
        .bottom(bar_height + px(theme.sizes.panel_gap))
        .w(px(theme.sizes.panel_width))
        // A narrow window leaves room beside the panel.
        .max_w(relative(0.9))
        .flex()
        .flex_col()
        .rounded(px(theme.shapes.panel_radius))
        .overflow_hidden()
        .bg(Hsla {
            a: 1.0,
            ..theme.sidebar_background
        });

    // A panel is as tall as its content, up to the room between the bars. A
    // long one scrolls.
    let room = (window_height
        - px(theme.sizes.title_bar_height)
        - px(theme.sizes.panel_gap) * 2.
        - bar_height)
        .max(px(160.));
    root = root.max_h(room);

    let (tabs, body, footer) = match panel {
        Panel::Track(track) => (
            track_tabs(theme, track),
            track_body(theme, track, tracks, cx).into_any_element(),
            Some(show_preferences(theme, cx).into_any_element()),
        ),
        Panel::Queue(queue) => (
            queue_tabs(theme, queue),
            queue_body(theme, queue, queue_items, cx).into_any_element(),
            None,
        ),
        Panel::Settings(tab) => (
            settings_tabs(theme, tab),
            settings_body(theme, tab, timeline, effect, open_select, cx).into_any_element(),
            (tab != Settings::Playback)
                .then(|| settings_footer(theme, open_select, cx).into_any_element()),
        ),
    };

    root = root.child(tab_bar(theme, tabs, cx));
    root = root.child(
        div()
            .id("panel-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(body),
    );
    if let Some(footer) = footer {
        root = root.child(footer);
    }
    root
}

/// A tab: its icon and label, and the panel it switches to.
type Tab = (Mark, &'static str, Panel, bool);

fn track_tabs(_theme: &Theme, active: Track) -> Vec<Tab> {
    vec![
        (
            Mark::Svg("settings-video"),
            "Video",
            Panel::Track(Track::Video),
            active == Track::Video,
        ),
        (
            Mark::Svg("ctl-audio"),
            "Audio",
            Panel::Track(Track::Audio),
            active == Track::Audio,
        ),
        (
            Mark::Svg("settings-subtitles"),
            "Subtitles",
            Panel::Track(Track::Subtitles),
            active == Track::Subtitles,
        ),
    ]
}

fn queue_tabs(_theme: &Theme, active: Queue) -> Vec<Tab> {
    vec![
        (
            Mark::Svg("queue"),
            "Queue",
            Panel::Queue(Queue::Items),
            active == Queue::Items,
        ),
        (
            Mark::Svg("bookmarks"),
            "Bookmarks",
            Panel::Queue(Queue::Bookmarks),
            active == Queue::Bookmarks,
        ),
        (
            Mark::Svg("chapters"),
            "Chapters",
            Panel::Queue(Queue::Chapters),
            active == Queue::Chapters,
        ),
    ]
}

fn settings_tabs(_theme: &Theme, active: Settings) -> Vec<Tab> {
    vec![
        (
            Mark::Svg("settings-playback"),
            "Playback",
            Panel::Settings(Settings::Playback),
            active == Settings::Playback,
        ),
        (
            Mark::Svg("settings-video"),
            "Video",
            Panel::Settings(Settings::Video),
            active == Settings::Video,
        ),
        (
            Mark::Svg("ctl-audio"),
            "Audio",
            Panel::Settings(Settings::Audio),
            active == Settings::Audio,
        ),
        (
            Mark::Svg("settings-subtitles"),
            "Subtitles",
            Panel::Settings(Settings::Subtitles),
            active == Settings::Subtitles,
        ),
    ]
}

/// The row of tabs at the top. The active tab has an orange underline.
/// The two-tone icon of a tab, when the design has one.
fn two_tone_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "settings-playback" => "playback",
        "settings-video" => "video",
        "settings-audio" | "ctl-audio" => "audio",
        "settings-subtitles" | "ctl-subtitles" => "subtitles",
        "queue" => "queue",
        "bookmarks" => "bookmarks",
        "chapters" => "chapters",
        _ => return None,
    })
}

fn tab_bar(theme: &Theme, tabs: Vec<Tab>, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut bar = div()
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .h(px(50.))
        // The panel's clip is square, so the bar rounds its own top corners.
        .rounded_t(px(theme.shapes.panel_radius))
        .bg(theme.settings_header);

    for (mark, label, target, active) in tabs {
        let color = if active {
            theme.fg_bright
        } else {
            theme.fg_tertiary
        };
        // The open tab's icon is two-tone: grey, with parts in the accent colour.
        let mark = match mark {
            Mark::Svg(name) => match (active, two_tone_name(name)) {
                (true, Some(two_tone)) => super::icon::duo_sized(theme, two_tone, px(20.)),
                _ => icon(name, px(16.), color).into_any_element(),
            },
        };

        let mut tab = div()
            .id(label)
            .flex()
            .flex_1()
            .h_full()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .cursor_pointer()
            .text_size(px(12.))
            .text_color(color)
            .child(mark)
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.panel = Some(target);
                cx.notify();
            }));
        if active {
            tab = tab.border_b_2().border_color(theme.accent);
        }
        bar = bar.child(tab);
    }
    bar
}

fn subheading(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .mt(px(8.))
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(first_heading(theme, label))
}

/// The heading of the first section, which has no rule above it.
fn first_heading(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .px(px(24.))
        .pt(px(16.))
        .pb(px(6.))
        .text_size(px(16.))
        .text_color(theme.fg_heading)
        .child(label)
}

/// One choice in a list. A check marks the selected one.
fn choice(theme: &Theme, label: impl Into<SharedString>, selected: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(40.))
        .px(px(24.))
        .child(
            div()
                .w(px(16.))
                .text_size(px(14.))
                .text_color(theme.accent)
                .child(if selected {
                    icon("check", px(16.), theme.accent).into_any_element()
                } else {
                    div().into_any_element()
                }),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(label.into()),
        )
}

/// A track row. Pressing it switches the player to that track.
fn track_choice(
    theme: &Theme,
    kind: Track,
    id: i32,
    label: &str,
    selected: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("track-{}-{id}", kind as u8)))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            match kind {
                Track::Audio => crate::engine::set_audio_track(cx, id),
                Track::Subtitles => crate::engine::set_subtitle_track(cx, id),
                Track::Video => {}
            }
            this.menu = None;
            cx.notify();
        }))
        .child(choice(theme, label.to_string(), selected))
}

/// An external subtitle file: a document icon and its name. A check marks
/// the selected file, and a swap icon appears on hover.
fn file_row(theme: &Theme, name: &'static str, selected: bool) -> impl IntoElement {
    let mut row = div()
        .group(name)
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(40.))
        .px(px(24.))
        .cursor_pointer()
        .hover(|style| style.bg(theme.settings_nav_selected))
        .child(icon("subtitle-file", px(16.), theme.fg_secondary))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(name),
        )
        .child(
            div()
                .invisible()
                .group_hover(name, |style| style.visible())
                .text_color(theme.fg_secondary)
                .child(icon("swap", px(16.), theme.fg_secondary)),
        );
    if selected {
        row = row.child(icon("check", px(16.), theme.accent));
    }
    row
}

/// A small heading in a track panel, with action icons on the right if given.
fn track_heading(
    theme: &Theme,
    label: &'static str,
    actions: Option<&[&'static str]>,
) -> impl IntoElement {
    let mut icons = div().flex().items_center().gap(px(20.));
    for name in actions.unwrap_or_default() {
        icons = icons.child(icon(name, px(24.), theme.fg_tertiary));
    }
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(60.))
        .px(px(28.))
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child(label)
        .child(icons)
}

/// The button at the bottom of a track panel that opens the full settings.
fn show_preferences(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div().p(px(20.)).child(
        div()
            .id("show-preferences")
            .flex()
            .items_center()
            .justify_center()
            .h(px(32.))
            .rounded(px(6.))
            .bg(theme.settings_header)
            .cursor_pointer()
            .text_sm()
            .text_color(theme.fg_tertiary)
            .child("Show Preferences")
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                crate::settings::open_window(cx);
            })),
    )
}

fn track_body(
    theme: &Theme,
    track: Track,
    tracks: &crate::engine::Tracks,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    match track {
        Track::Video => div()
            .flex()
            .flex_col()
            .child(track_heading(theme, "Embedded Tracks", None))
            .child(choice(theme, "None", false))
            .child(choice(theme, "Track 1", true))
            .into_any_element(),
        Track::Audio => {
            let mut list =
                div()
                    .flex()
                    .flex_col()
                    .child(track_heading(theme, "Embedded Tracks", None));
            for entry in &tracks.audio {
                list = list.child(track_choice(
                    theme,
                    Track::Audio,
                    entry.id,
                    &entry.name,
                    entry.id == tracks.audio_current,
                    cx,
                ));
            }
            list.child(div().h(px(12.)))
                .child(track_heading(theme, "Output Device", Some(&["resync"])))
                .child(choice(theme, "Speakers", false))
                .child(choice(theme, "Headphones", true))
                .into_any_element()
        }
        Track::Subtitles => {
            let mut list =
                div()
                    .flex()
                    .flex_col()
                    .child(track_heading(theme, "Embedded Tracks", None));
            for entry in &tracks.subtitles {
                list = list.child(track_choice(
                    theme,
                    Track::Subtitles,
                    entry.id,
                    &entry.name,
                    entry.id == tracks.subtitle_current,
                    cx,
                ));
            }
            list.child(div().h(px(12.)))
                .child(track_heading(
                    theme,
                    "External Tracks",
                    Some(&["edit", "plus"]),
                ))
                .child(file_row(theme, "The_Wand_S01_EN.srt", false))
                .into_any_element()
        }
    }
}

/// The header row of a queue, bookmarks or chapters list: a summary, then
/// small action buttons on the right.
fn list_toolbar(
    theme: &Theme,
    summary: impl Into<SharedString>,
    actions: &[&'static str],
) -> impl IntoElement {
    let mut right = div().flex().items_center().gap(px(12.));
    for action in actions {
        let name = match *action {
            "↓↑" => "sort",
            "⟳" => "repeat",
            "⤮" => "shuffle",
            "−" => "remove",
            _ => "plus",
        };
        right = right.child(icon(name, px(24.), theme.fg_secondary));
    }
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(40.))
        .px(px(24.))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(summary.into()),
        )
        .child(right)
}

/// One row of a list: the left label, and the right time or number.
fn list_row(
    theme: &Theme,
    leading: impl IntoElement,
    label: impl Into<SharedString>,
    trailing: impl Into<SharedString>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(40.))
        .px(px(24.))
        .child(leading)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(label.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(trailing.into()),
        )
}

fn queue_body(
    theme: &Theme,
    queue: Queue,
    queued: &[std::path::PathBuf],
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    match queue {
        Queue::Items => {
            let mut body = div().flex().flex_col().child(list_toolbar(
                theme,
                format!("{} items", queued.len()),
                &["↓↑", "⟳", "⤮", "−", "+"],
            ));
            for (index, path) in queued.iter().enumerate() {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                body = body.child(
                    div()
                        .id(SharedString::from(format!("queued-{index}")))
                        .cursor_pointer()
                        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                            crate::engine::play_queued(cx, index);
                            cx.notify();
                        }))
                        .child(list_row(
                            theme,
                            icon("move", px(24.), theme.fg_tertiary),
                            name,
                            "",
                        )),
                );
            }
            body.into_any_element()
        }
        Queue::Bookmarks => div()
            .flex()
            .flex_col()
            .child(list_toolbar(theme, "2 Bookmarks", &["−", "+"]))
            .child(list_row(theme, div(), "DON'T BLINK 1", "00:00:42:023"))
            .child(list_row(theme, div(), "DON'T BLINK 2", "00:00:44:125"))
            .into_any_element(),
        Queue::Chapters => {
            let chapters = [
                ("Winter", "00:02:15"),
                ("Spring", "00:29:45"),
                ("Summer", "00:51:30"),
                ("Fall", "01:13:50"),
                ("Winter (5 Years Later)", "01:44:10"),
            ];
            let numbers = ["1", "2", "3", "4", "5"];
            let mut body = div().flex().flex_col();
            for (number, (name, time)) in numbers.into_iter().zip(chapters) {
                body = body.child(list_row(
                    theme,
                    div()
                        .w(px(16.))
                        .text_sm()
                        .text_color(theme.accent)
                        .child(number),
                    name,
                    time,
                ));
            }
            body.into_any_element()
        }
    }
}

/// A row with a label on the left and its control on the right.
fn field(theme: &Theme, label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .h(px(48.))
        .px(px(24.))
        .child(div().text_sm().text_color(theme.fg_tertiary).child(label))
        .child(control)
}

/// A short dropdown that shows its current value.
fn select(theme: &Theme, value: &'static str, width: Pixels) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w(width)
        .h(px(46.))
        .px(px(16.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .text_sm()
        .text_color(theme.fg_primary)
        .child(value)
        .child(icon("settings-chevron-down", px(18.), theme.fg_secondary))
}

/// A wide button that opens an effect section.
fn expand_button(theme: &Theme, target: Effect, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .id(match target {
            Effect::Equalizer => "expand-equalizer",
            Effect::Essential => "expand-essential",
            Effect::Compressor => "expand-compressor",
            Effect::Spatializer => "expand-spatializer",
            Effect::Widener => "expand-widener",
            Effect::Crop => "expand-crop",
            Effect::Colors => "expand-colors",
        })
        .flex()
        .items_center()
        .justify_between()
        .h(px(48.))
        .mx(px(20.))
        .px(px(16.))
        .rounded(px(6.))
        .bg(theme.settings_header)
        .cursor_pointer()
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child("Expand Settings")
        .child(icon("settings-chevron-right", px(18.), theme.fg_tertiary))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.effect = Some(target);
            cx.notify();
        }))
}

/// A row of value fields and sliders, each labelled. Values are fixed.
fn settings_body(
    theme: &Theme,
    tab: Settings,
    timeline: bool,
    effect: Option<Effect>,
    open_select: Option<Select>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    match tab {
        Settings::Playback => {
            playback_settings(theme, timeline, open_select, cx).into_any_element()
        }
        Settings::Video => video_settings(theme, effect, open_select, cx).into_any_element(),
        Settings::Audio => audio_settings(theme, effect, open_select, cx).into_any_element(),
        Settings::Subtitles => subtitle_settings(theme, cx).into_any_element(),
    }
}

fn playback_settings(
    theme: &Theme,
    timeline: bool,
    open_select: Option<Select>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .pt(px(10.))
        .child(field(
            theme,
            "Show Subtitle Timeline on Seekbar",
            widgets::toggle(
                theme,
                "panel-subtitle-timeline",
                timeline,
                cx.listener(|this, _, _, cx| {
                    this.subtitle_timeline = !this.subtitle_timeline;
                    cx.notify();
                }),
            ),
        ))
        .child(field(
            theme,
            "Show Statistics",
            widgets::toggle(theme, "panel-statistics", false, |_, _, _| {}),
        ))
        .child(field(
            theme,
            "Reverse",
            widgets::toggle(theme, "panel-reverse", false, |_, _, _| {}),
        ))
        .child(field(theme, "Sleep Timer", select(theme, "Off", px(218.))))
        .child(field(
            theme,
            "Audio Visualizer",
            select_control(
                theme,
                Select::Visualizer,
                "Disabled",
                VISUALIZER,
                0,
                px(218.),
                open_select,
                cx,
            ),
        ))
        .child(field(theme, "Speed", value_text(theme, "1x")))
        .child(div().px(px(24.)).pb(px(8.)).child(slider(
            theme,
            0.43,
            &["0.25", "0.5", "0.75", "1", "1.25", "1.5", "1.75", "2"],
        )))
}

/// A small value box, like the number fields in the design.
/// A delay slider: its label and current value, then a slider from -10 to 10
/// seconds. Pressing or dragging sets the delay.
fn delay_slider(
    theme: &Theme,
    label: &'static str,
    cx: &Context<PlayerView>,
    subtitles: bool,
) -> impl IntoElement {
    let seconds = crate::engine::delay_seconds(cx, subtitles);
    let fraction = (seconds + 10.0) / 20.0;
    let bounds = crate::engine::delay_bounds(cx, subtitles).unwrap_or_default();
    let measured = Rc::clone(&bounds);
    let pressed = Rc::clone(&bounds);
    let dragged = Rc::clone(&bounds);

    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pb(px(10.))
        .child(field(
            theme,
            label,
            value_text_owned(theme, format!("{seconds:.3} s")),
        ))
        .child(
            div()
                .relative()
                .mx(px(20.))
                .cursor_pointer()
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
                .child(effects::bar(theme, fraction))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |_, event: &MouseDownEvent, _, cx| {
                        if let Some(bounds) = pressed.get() {
                            crate::engine::set_delay_seconds(
                                cx,
                                subtitles,
                                seconds_at(event.position.x, bounds),
                            );
                            cx.notify();
                        }
                    }),
                )
                .on_mouse_move(cx.listener(move |_, event: &MouseMoveEvent, _, cx| {
                    if event.pressed_button == Some(MouseButton::Left)
                        && let Some(bounds) = dragged.get()
                    {
                        crate::engine::set_delay_seconds(
                            cx,
                            subtitles,
                            seconds_at(event.position.x, bounds),
                        );
                        cx.notify();
                    }
                })),
        )
        .child(delay_labels(theme))
}

/// The delay in seconds for a pointer x over a delay slider, from -10 to 10.
fn seconds_at(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    -10.0 + 20.0 * ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0)
}

fn value_text(theme: &Theme, value: &'static str) -> impl IntoElement {
    value_text_owned(theme, value.to_string())
}

fn value_text_owned(theme: &Theme, value: String) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(140.))
        .h(px(36.))
        .px(px(14.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_primary)
        .child(value)
}

/// The labels under a delay slider.
fn delay_labels(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .mx(px(20.))
        .text_size(px(11.))
        .text_color(theme.fg_tertiary)
        .child("-10 s")
        .child("0 s")
        .child("10 s")
}

fn video_settings(
    theme: &Theme,
    effect: Option<Effect>,
    open_select: Option<Select>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(first_heading(theme, "Defaults"))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .px(px(24.))
                .py(px(5.))
                .child(div().text_sm().text_color(theme.fg_secondary).child("Flip"))
                .child(widgets::segmented(
                    theme,
                    &["None", "Horizontal", "Vertical"],
                    0,
                    |_, _, _| {},
                )),
        )
        .child(field(theme, "Rotate", value_text(theme, "0 deg")))
        .child(field(
            theme,
            "Zoom",
            select(theme, "1:1 Original", px(218.)),
        ))
        .child(field(
            theme,
            "HDR",
            select_control(
                theme,
                Select::Hdr,
                "Auto",
                HDR,
                0,
                px(218.),
                open_select,
                cx,
            ),
        ))
        .child(field(
            theme,
            "Resolution",
            select(theme, "Best Available", px(218.)),
        ))
        .child(field(
            theme,
            "Aspect Ratio",
            select(theme, "Default", px(218.)),
        ))
        .child(field(theme, "Crop", select(theme, "Default", px(218.))))
        .child(field(theme, "Render", select(theme, "Local", px(218.))))
        .child(subheading(theme, "Filters"))
        .child(effect_group(
            theme,
            "Essential",
            Effect::Essential,
            effect,
            cx,
        ))
        .child(effect_group(theme, "Crop", Effect::Crop, effect, cx))
        .child(effect_group(theme, "Colors", Effect::Colors, effect, cx))
}

/// A label over an effect section: its "Expand Settings" button, or the open
/// section when it is the one that is open.
fn effect_group(
    theme: &Theme,
    label: &'static str,
    target: Effect,
    open: Option<Effect>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let body = if open == Some(target) {
        match target {
            Effect::Essential => effects::essential(theme, cx).into_any_element(),
            Effect::Crop => effects::crop(theme, cx).into_any_element(),
            Effect::Colors => effects::colors(theme, cx).into_any_element(),
            Effect::Compressor => effects::compressor(theme, cx).into_any_element(),
            Effect::Spatializer => effects::spatializer(theme, cx).into_any_element(),
            Effect::Widener => effects::widener(theme, cx).into_any_element(),
            Effect::Equalizer => effects::equalizer(theme, cx).into_any_element(),
        }
    } else {
        expand_button(theme, target, cx).into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .pb(px(8.))
        .child(
            div()
                .px(px(24.))
                .py(px(8.))
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(label),
        )
        .child(body)
}

/// An audio filter: a rule, its name with an on/off switch, and its section.
fn filter_section(
    theme: &Theme,
    label: &'static str,
    id: &'static str,
    target: Effect,
    open: Option<Effect>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .mt(px(8.))
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(field(
            theme,
            label,
            widgets::toggle(theme, id, false, |_, _, _| {}),
        ))
        .child(effect_group(theme, "", target, open, cx))
}

fn audio_settings(
    theme: &Theme,
    effect: Option<Effect>,
    open_select: Option<Select>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(first_heading(theme, "Defaults"))
        .child(field(theme, "Audio Track", value_text(theme, "1")))
        .child(field(theme, "Audio Language", value_text(theme, "English")))
        .child(field(
            theme,
            "Stereo Mode",
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(68.))
                .h(px(32.))
                .rounded(px(6.))
                .bg(theme.seek_played)
                .text_sm()
                .text_color(theme.accent)
                .child("Test"),
        ))
        .child(
            div()
                .px(px(20.))
                .pb(px(10.))
                .child(select(theme, "Mono", px(360.))),
        )
        .child(subheading(theme, "Synchronization"))
        .child(delay_slider(theme, "Audio Track Delay", cx, false))
        .child(subheading(theme, "Filters"))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .px(px(24.))
                .py(px(5.))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_secondary)
                        .child("Equalizer"),
                )
                .child(select_control(
                    theme,
                    Select::EqPreset,
                    "None",
                    EQ_PRESETS,
                    0,
                    px(352.),
                    open_select,
                    cx,
                )),
        )
        .child(match effect {
            Some(Effect::Equalizer) => effects::equalizer(theme, cx).into_any_element(),
            _ => expand_button(theme, Effect::Equalizer, cx).into_any_element(),
        })
        .child(field(
            theme,
            "2 Pass",
            widgets::toggle(theme, "panel-two-pass", false, |_, _, _| {}),
        ))
        .child(filter_section(
            theme,
            "Compressor",
            "panel-compressor",
            Effect::Compressor,
            effect,
            cx,
        ))
        .child(filter_section(
            theme,
            "Spatializer",
            "panel-spatializer",
            Effect::Spatializer,
            effect,
            cx,
        ))
        .child(filter_section(
            theme,
            "Stereo Widener",
            "panel-widener",
            Effect::Widener,
            effect,
            cx,
        ))
        .child(div().h(px(1.)).w_full().mt(px(8.)).bg(theme.divider))
        .child(field(
            theme,
            "Adjust Pitch",
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child("4.0 semitones"),
        ))
        .child(
            div()
                .px(px(20.))
                .pb(px(16.))
                .child(effects::pitch_slider(theme)),
        )
}

fn subtitle_settings(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .child(first_heading(theme, "Defaults"))
        .child(field(theme, "Subtitle Track", value_text(theme, "1")))
        .child(field(
            theme,
            "Subtitle Language",
            value_text(theme, "English"),
        ))
        .child(subheading(theme, "Synchronization"))
        .child(delay_slider(theme, "Subtitle Track Delay", cx, true))
        .child(field(
            theme,
            "Subtitle Speed",
            value_text(theme, "1.000 fps"),
        ))
        .child(div().px(px(24.)).pb(px(8.)).child(slider(theme, 0.0, &[])))
        .child(field(
            theme,
            "Subtitle Duration Factor",
            value_text(theme, "0.000"),
        ))
        .child(div().px(px(24.)).pb(px(8.)).child(slider(theme, 0.0, &[])))
        .child(subheading(theme, "Appearance"))
        .child(field(
            theme,
            "Embedded Sub Format",
            widgets::toggle(theme, "panel-embedded-sub", false, |_, _, _| {}),
        ))
        .child(field(theme, "Subtitle Font", value_text(theme, "Inter")))
        .child(field(
            theme,
            "Text Color",
            color_value(theme, "#B8B8B8", 0xb8b8b8),
        ))
        .child(field(
            theme,
            "Outline Color",
            color_value(theme, "#0C0C0C", 0x0c0c0c),
        ))
}

/// A colour field: the hex value on the left and its swatch on the right.
fn color_value(theme: &Theme, hex: &'static str, swatch: u32) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w(px(152.))
        .h(px(32.))
        .px(px(12.))
        .rounded(px(6.))
        .bg(theme.settings_field)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(hex)
        .child(div().size(px(16.)).rounded(px(2.)).bg(rgb(swatch)))
}

/// The footer of the quick-settings panel: the preset, and a link to the full
/// settings window.
fn settings_footer(
    theme: &Theme,
    open_select: Option<Select>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(20.))
        .child(select_control(
            theme,
            Select::Preset,
            "Default Preset",
            PRESETS,
            5,
            px(360.),
            open_select,
            cx,
        ))
        .child(
            div()
                .id("advanced-settings")
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .h(px(28.))
                .cursor_pointer()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(icon("ctl-settings", px(18.), theme.fg_tertiary))
                .child("Open Advanced Settings")
                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                    crate::settings::open_window(cx);
                })),
        )
}
