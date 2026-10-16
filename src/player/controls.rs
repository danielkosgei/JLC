use std::{
    cell::Cell,
    rc::Rc,
    sync::{Arc, LazyLock},
};

use gpui::{prelude::*, *};

use super::{
    PlayerView,
    icon::icon,
    layout::{self, Control, Dragged},
    panels::{self, Panel, Queue, Settings, Track},
};
use crate::{engine, theme::Theme};

/// The height of the bar when it is on one row.
pub const HEIGHT: Pixels = px(54.);

/// How the bar is laid out. Video uses the standard bar. The design also has
/// a waveform seek bar, and a music bar with 15-second skips.
#[derive(Clone, Copy, PartialEq)]
pub enum Bar {
    Standard,
    Waveform,
    Music,
}

impl Bar {
    /// The next layout, used when the seek bar is right-clicked.
    pub fn next(self) -> Self {
        match self {
            Bar::Standard => Bar::Waveform,
            Bar::Waveform => Bar::Music,
            Bar::Music => Bar::Standard,
        }
    }
}

// Full-colour SVGs from the design. They are drawn as exported, not tinted.
static SETTINGS_WRAPPER: LazyLock<Arc<Image>> = LazyLock::new(|| {
    svg_image(include_bytes!(
        "../../assets/icons/vlc/settings-wrapper.svg"
    ))
});
static SETTINGS_WRAPPER_HOVER: LazyLock<Arc<Image>> = LazyLock::new(|| {
    svg_image(include_bytes!(
        "../../assets/icons/vlc/settings-wrapper-hover.svg"
    ))
});

fn svg_image(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
}

/// Where the volume bar was last painted, in window coordinates. The bar's
/// mouse handlers need it to turn a pointer position into a volume.
pub type TrackBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

/// Everything the controls bar shows that the player can change.
#[derive(Clone, Copy)]
pub struct BarState {
    pub bar: Bar,
    pub playing: bool,
    pub volume: f32,
    pub muted: bool,
    pub timeline: bool,
    pub panel: Option<Panel>,
    /// From 0.0 to 1.0 through the file.
    pub position: f32,
    /// Milliseconds into the file, negative when nothing is loaded.
    pub time: i64,
    /// Milliseconds, negative when unknown.
    pub length: i64,
}

/// The height of the seek row and of the controls row when the bar is on two rows.
pub const SEEK_ROW: Pixels = px(44.);
pub const CONTROLS_ROW: Pixels = px(56.);

/// The two-row bar's total height, so the customize overlay can stop above it.
pub const TWO_ROWS: Pixels = px(100.);

/// Transport controls, seek bar and volume at the bottom of the window. A bar
/// the user has put controls on is drawn on two rows, with the seek bar above
/// the controls. While customizing, `draft` is drawn in place of the saved
/// layout, and its two zones take dropped controls.
pub fn controls(
    theme: &Theme,
    state: BarState,
    track: &TrackBounds,
    seek: &TrackBounds,
    draft: Option<&layout::Layout>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let customizing = draft.is_some();
    let layout = draft.cloned().unwrap_or_else(|| layout::current(cx));

    if !customizing && !layout.customized() {
        return div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(20.))
            .w_full()
            .h(HEIGHT)
            .px(px(20.))
            .py(px(11.))
            .bg(theme.controls_background)
            .child(transport(theme, state.bar, state.playing, cx))
            .child(seek_bar(theme, state, seek, cx))
            .child(volume_and_extras(theme, state, track, cx))
            .into_any_element();
    }

    let names = Names::of(cx);

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .bg(theme.controls_background)
        .child(
            div()
                .flex()
                .items_center()
                .h(SEEK_ROW)
                .px(px(20.))
                .child(seek_bar(theme, state, seek, cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(20.))
                .h(CONTROLS_ROW)
                .px(px(20.))
                .child(zone(
                    theme,
                    "zone-left",
                    &layout.left,
                    false,
                    customizing,
                    &names,
                    cx,
                ))
                .child(transport(theme, state.bar, state.playing, cx))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap(px(20.))
                        .child(zone(
                            theme,
                            "zone-right",
                            &layout.right,
                            true,
                            customizing,
                            &names,
                            cx,
                        ))
                        .child(volume_and_extras(theme, state, track, cx)),
                ),
        )
        .into_any_element()
}

/// The names the bar shows for what is playing.
pub struct Names {
    /// The file's name, or nothing when nothing is loaded.
    pub file: String,
    /// The name of the file's folder, or nothing.
    pub folder: String,
    /// The title in the top bar: the file's name, or the app's.
    pub title: String,
    /// The folder shown in the top bar.
    pub location: String,
}

impl Names {
    pub fn of(cx: &App) -> Self {
        let snapshot = engine::snapshot(cx);
        let file = snapshot
            .current
            .as_deref()
            .and_then(|path| path.file_stem())
            .map(|stem| stem.to_string_lossy().replace('_', " "))
            .unwrap_or_default();
        let folder = snapshot
            .current
            .as_deref()
            .and_then(|path| path.parent())
            .and_then(|parent| parent.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            title: if file.is_empty() {
                concat!(env!("APP_NAME"), " Media Player").to_string()
            } else {
                file.clone()
            },
            location: if folder.is_empty() {
                "Videos".to_string()
            } else {
                folder.clone()
            },
            file,
            folder,
        }
    }
}

/// One zone of the controls row. While customizing it is outlined, takes
/// dropped controls, and its controls can be dragged to reorder or remove them.
fn zone(
    theme: &Theme,
    id: &'static str,
    controls: &[Control],
    right: bool,
    customizing: bool,
    names: &Names,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let mut row = div()
        .id(id)
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(8.))
        .h(px(40.));

    if customizing {
        row = row
            .px(px(4.))
            .rounded(px(4.))
            .border_1()
            .border_dashed()
            .border_color(theme.border)
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                if let Some(draft) = this.customizing.as_mut() {
                    draft.drop_on(dragged, right, None);
                    cx.notify();
                }
            }));
    }

    for (index, control) in controls.iter().enumerate() {
        row = row.child(zone_item(
            theme,
            *control,
            (right, index),
            customizing,
            names,
            cx,
        ));
    }
    row
}

/// One control in a zone. Spacers are empty space, dividers are a rule, names
/// are text, and the rest run their action when pressed. While customizing
/// every control is a tile that can be dragged.
fn zone_item(
    theme: &Theme,
    control: Control,
    at: (bool, usize),
    customizing: bool,
    names: &Names,
    cx: &Context<PlayerView>,
) -> AnyElement {
    let (right, index) = at;
    let face = match control {
        Control::Spacer => div().w(px(16.)).h(px(24.)).into_any_element(),
        Control::Divider => icon("divider", px(24.), theme.border).into_any_element(),
        Control::FileName => div()
            .text_size(px(14.))
            .text_color(theme.fg_primary)
            .child(names.file.clone())
            .into_any_element(),
        Control::FolderName => div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(14.))
            .text_color(theme.fg_primary)
            .child(icon("folder", px(24.), theme.fg_primary))
            .child(names.folder.clone())
            .into_any_element(),
        Control::Location => div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(14.))
            .text_color(theme.fg_primary)
            .child(icon("videos", px(24.), theme.fg_primary))
            .child(names.location.clone())
            .into_any_element(),
        Control::Title => div()
            .text_size(px(14.))
            .text_color(theme.fg_primary)
            .child(names.title.clone())
            .into_any_element(),
        _ => icon(layout::icon_of(control), px(24.), theme.fg_primary).into_any_element(),
    };

    let item = div()
        .id(("bar-control", index + if right { 1000 } else { 0 }))
        .flex_none()
        .child(face);

    if customizing {
        let label = layout::label_of(control);
        let dragged = Dragged {
            control,
            from: Some((right, index)),
        };
        return item
            .cursor_pointer()
            .on_drag(dragged, move |_, _, _, cx| {
                cx.new(|_| super::customize::DragPreview(label.to_string()))
            })
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                if let Some(draft) = this.customizing.as_mut() {
                    draft.drop_on(dragged, right, Some(index));
                    cx.notify();
                }
            }))
            .into_any_element();
    }

    match control {
        Control::Spacer
        | Control::Divider
        | Control::FileName
        | Control::FolderName
        | Control::Location
        | Control::Title => item.into_any_element(),
        Control::Menu => item
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.menu = Some(super::menu::Opened {
                        kind: super::menu::Kind::App,
                        position: event.position,
                    });
                    cx.notify();
                }),
            )
            .into_any_element(),
        Control::Fullscreen => item
            .cursor_pointer()
            .on_click(|_, window, _| window.toggle_fullscreen())
            .into_any_element(),
        _ => item
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.run_control(control, cx);
            }))
            .into_any_element(),
    }
}

fn transport(theme: &Theme, bar: Bar, playing: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_none()
        .child(step_button(theme, "prev", -1, cx));

    if bar == Bar::Music {
        row = row.child(seek_button(theme, "skip-back-15", -engine::SKIP_SEEK, cx));
    }
    row = row.child(
        div()
            .id("play-pause")
            .cursor_pointer()
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                engine::toggle_play(cx);
                cx.notify();
            }))
            .child(play_button(theme, playing)),
    );
    if bar == Bar::Music {
        row = row.child(seek_button(theme, "skip-forward-15", engine::SKIP_SEEK, cx));
    }
    row.child(step_button(theme, "next", 1, cx))
}

/// The play and pause button, drawn in theme colours so it follows the chosen
/// accent. Play is accent-coloured; pause is grey, as in the design.
fn play_button(theme: &Theme, playing: bool) -> impl IntoElement {
    let (background, glyph) = if playing {
        (theme.fg_tertiary, theme.controls_background)
    } else {
        (theme.accent, theme.accent_text)
    };

    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(54.))
        .h(px(28.))
        .rounded(px(6.))
        .bg(background)
        .child(icon(if playing { "pause" } else { "play" }, px(24.), glyph))
}

/// A 15-second skip button.
/// A transport icon that moves to the previous (-1) or next (1) file.
fn step_button(
    theme: &Theme,
    name: &'static str,
    delta: isize,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .id(name)
        .cursor_pointer()
        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            engine::step(cx, delta);
            cx.notify();
        }))
        .child(icon(name, px(24.), theme.fg_primary))
}

/// A transport icon that skips `millis` through the file.
fn seek_button(
    theme: &Theme,
    name: &'static str,
    millis: i64,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .id(name)
        .cursor_pointer()
        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            engine::seek_by(cx, millis);
            cx.notify();
        }))
        .child(icon(name, px(24.), theme.fg_primary))
}

/// Formats milliseconds as hh:mm:ss, or dashes when the time isn't known.
fn clock(millis: i64) -> String {
    if millis < 0 {
        return "--:--:--".into();
    }
    let seconds = millis / 1000;
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// The seek bar. Right-clicking it changes the bar's layout.
fn seek_bar(
    theme: &Theme,
    state: BarState,
    seek: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let bar = state.bar;
    // The subtitle timeline only replaces the standard bar.
    let subtitles = state.timeline && bar == Bar::Standard;
    let (start, end) = if subtitles {
        ("00:01:50*".to_string(), "00:02:40*".to_string())
    } else {
        (clock(state.time), clock(state.length))
    };

    let track = if subtitles {
        timeline_track(theme).into_any_element()
    } else {
        match bar {
            Bar::Standard => standard_track(theme, state.position, seek, cx).into_any_element(),
            Bar::Waveform | Bar::Music => waveform_track(theme).into_any_element(),
        }
    };

    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_1()
        .min_w_0()
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.bar = this.bar.next();
                cx.notify();
            }),
        )
        .child(time_label(theme, start))
        .child(track)
        .child(time_label(theme, end))
}

/// The plain seek bar: a dark track with the played part filled. Pressing or
/// dragging on it seeks to the pointer's position along the bar.
fn standard_track(
    theme: &Theme,
    position: f32,
    seek: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let measured = Rc::clone(seek);
    let pressed = Rc::clone(seek);
    let dragged = Rc::clone(seek);

    div()
        .relative()
        .flex_1()
        .h(px(28.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .cursor_pointer()
        // Records the bar's bounds each frame, so the handlers know where it is.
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
                .top(px(2.))
                .left(px(2.))
                .h(px(24.))
                .w(relative(position))
                .rounded(px(4.))
                .bg(theme.seek_played),
        )
        .child(
            div()
                .absolute()
                .top(px(2.))
                .left(relative(position))
                .h(px(24.))
                .w(px(8.))
                .rounded(px(4.))
                .bg(theme.accent),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(bounds) = pressed.get() {
                    this.seek_to_from(event.position.x, bounds, cx);
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && let Some(bounds) = dragged.get()
            {
                this.seek_to_from(event.position.x, bounds, cx);
                cx.notify();
            }
        }))
}

/// The subtitle timeline: the seek bar split into subtitle segments, with
/// buttons at each end to adjust them. Segments are fixed until playback is
/// wired up.
fn timeline_track(theme: &Theme) -> impl IntoElement {
    const SEGMENTS: usize = 24;
    const PLAYED: usize = 11;

    let mut segments = div()
        .absolute()
        .top(px(3.))
        .bottom(px(3.))
        .left(px(46.))
        .right(px(46.))
        .flex()
        .items_center()
        .gap(px(3.));

    for index in 0..SEGMENTS {
        let color = if index < PLAYED {
            theme.seek_played
        } else {
            theme.settings_option
        };
        segments = segments.child(div().flex_1().h_full().rounded(px(2.)).bg(color));
    }

    div()
        .relative()
        .flex_1()
        .h(px(28.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .child(segments)
        .child(
            div()
                .absolute()
                .top(px(2.))
                .left(relative(0.5))
                .h(px(24.))
                .w(px(8.))
                .rounded(px(4.))
                .bg(theme.accent),
        )
        .child(timeline_button(theme, "‹", px(4.), true))
        .child(timeline_button(theme, "−", px(24.), true))
        .child(timeline_button(theme, "+", px(24.), false))
        .child(timeline_button(theme, "›", px(4.), false))
}

/// A small orange button at one end of the timeline.
fn timeline_button(
    theme: &Theme,
    glyph: &'static str,
    offset: Pixels,
    left: bool,
) -> impl IntoElement {
    let mut button = div()
        .absolute()
        .top(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .w(px(18.))
        .h(px(20.))
        .rounded(px(3.))
        .bg(theme.accent)
        .text_size(px(12.))
        .text_color(theme.controls_background)
        .child(glyph);

    button = if left {
        button.left(offset)
    } else {
        button.right(offset)
    };
    button
}

/// The waveform seek bar: thin bars of varying height. The played part is
/// orange. The heights are fixed, since there is no real audio to draw yet.
fn waveform_track(theme: &Theme) -> impl IntoElement {
    const BARS: usize = 150;
    const PLAYED: usize = 30;

    let mut waveform = div()
        .flex()
        .items_center()
        .justify_between()
        .flex_1()
        .h_full()
        .px(px(4.));

    for index in 0..BARS {
        // A fixed pattern that looks like a waveform.
        let height = 4.0 + ((index * 7919) % 97) as f32 / 97.0 * 18.0;
        let color = if index < PLAYED {
            theme.accent
        } else {
            theme.fg_tertiary
        };
        waveform = waveform.child(div().w(px(2.)).h(px(height)).rounded(px(1.)).bg(color));
    }

    div()
        .flex()
        .items_center()
        .flex_1()
        .h(px(28.))
        .rounded(px(6.))
        .bg(theme.seek_track)
        .child(waveform)
}

fn time_label(theme: &Theme, text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(76.))
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(text.into())
}

fn volume_and_extras(
    theme: &Theme,
    state: BarState,
    track: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let open = state.panel;
    let mut extras = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .ml(px(8.))
        .child(panel_button(
            theme,
            "ctl-audio",
            open == Some(Panel::Track(Track::Audio)),
            Panel::Track(Track::Audio),
            cx,
        ));

    if state.bar == Bar::Standard {
        extras = extras.child(panel_button(
            theme,
            "ctl-subtitles",
            open == Some(Panel::Track(Track::Subtitles)),
            Panel::Track(Track::Subtitles),
            cx,
        ));
    }
    extras = extras
        .child(settings_button(
            matches!(open, Some(Panel::Settings(_))),
            cx,
        ))
        .child(panel_button(
            theme,
            "ctl-queue",
            matches!(open, Some(Panel::Queue(_))),
            Panel::Queue(Queue::Items),
            cx,
        ));

    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_none()
        .child(mute_button(theme, state.muted, cx))
        .child(volume_slider(theme, state.volume, state.muted, track, cx))
        .child(extras)
        .child(fullscreen_button(theme, cx))
}

/// Toggles fullscreen. It sits at the end of the bar, as in the design.
fn fullscreen_button(theme: &Theme, _cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .id("fullscreen")
        .flex()
        .items_center()
        .justify_center()
        .ml(px(8.))
        .cursor_pointer()
        .on_click(|_, window, _| window.toggle_fullscreen())
        .child(icon("win-fullscreen", px(24.), theme.fg_primary))
}

/// A bar icon that opens `target` in the panel area. It is orange while open.
fn panel_button(
    theme: &Theme,
    name: &'static str,
    open: bool,
    target: Panel,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let color = if open { theme.accent } else { theme.fg_primary };
    let shown = match (open, name) {
        (true, "ctl-audio") => "active-audio",
        (true, "ctl-subtitles") => "active-subtitles",
        (true, "ctl-queue") => "active-queue",
        _ => name,
    };

    div()
        .id(name)
        .cursor_pointer()
        .child(icon(shown, px(24.), color))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.panel = panels::toggle(this.panel, target);
            cx.notify();
        }))
}

/// The speaker icon. Pressing it mutes or unmutes, and it is dimmed while muted.
fn mute_button(theme: &Theme, muted: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    let color = if muted {
        theme.fg_tertiary
    } else {
        theme.fg_primary
    };

    div()
        .cursor_pointer()
        .child(icon("volume", px(24.), color))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_, _: &MouseDownEvent, _, cx| {
                engine::set_muted(cx, !muted);
                cx.notify();
            }),
        )
}

/// How far along the wedge each volume reaches, from the design's states:
/// 10% fills 8% of the width, 100% fills 73%, and 200% fills it all.
const VOLUME_CURVE: [(f32, f32); 5] = [
    (0.0, 0.0),
    (10.0, 0.08),
    (50.0, 0.38),
    (100.0, 0.73),
    (200.0, 1.0),
];

/// The fraction of the wedge a volume percentage fills.
fn volume_to_fraction(percent: f32) -> f32 {
    for pair in VOLUME_CURVE.windows(2) {
        let ((v0, f0), (v1, f1)) = (pair[0], pair[1]);
        if percent <= v1 {
            return f0 + (f1 - f0) * ((percent - v0) / (v1 - v0)).clamp(0.0, 1.0);
        }
    }
    1.0
}

/// The volume percentage a position along the wedge stands for.
pub fn fraction_to_volume(fraction: f32) -> f32 {
    for pair in VOLUME_CURVE.windows(2) {
        let ((v0, f0), (v1, f1)) = (pair[0], pair[1]);
        if fraction <= f1 {
            return v0 + (v1 - v0) * ((fraction - f0) / (f1 - f0)).clamp(0.0, 1.0);
        }
    }
    200.0
}

/// The colours of the fill along the wedge, as positions from 0 to 1, with the
/// design's 20% black overlay on them.
fn heat_stops(light: bool) -> [(f32, Hsla); 4] {
    // Dark: 20% black over the colours. Light: 20% white.
    let overlay = |channel: f32| {
        if light {
            channel * 0.8 + 0.2
        } else {
            channel * 0.8
        }
    };
    let stop = |position: f32, hex: u32| {
        let color = rgb(hex);
        let shaded = Rgba {
            r: overlay(color.r),
            g: overlay(color.g),
            b: overlay(color.b),
            a: 1.0,
        };
        (position, Hsla::from(shaded))
    };
    [
        stop(0.0, 0x95d318),
        stop(0.5788, 0xb2a918),
        stop(0.7924, 0xd37918),
        stop(1.0, 0xff3737),
    ]
}

/// The outline of the volume wedge in a box of `width` by `height`: thin and
/// rounded at the left, tallest at the right, centred on the middle line.
fn wedge_path(origin: Point<Pixels>, width: f32, height: f32) -> Option<Path<Pixels>> {
    const LEFT_HALF: f32 = 5.35;
    const RIGHT_HALF: f32 = 13.7;
    const CORNER: f32 = 4.0;

    let middle = height / 2.0;
    let half_at = |x: f32| LEFT_HALF + (RIGHT_HALF - LEFT_HALF) * (x / width);
    let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
    let top = |x: f32| middle - half_at(x);
    let bottom = |x: f32| middle + half_at(x);

    // The left end is a half circle, as tall as the wedge is there.
    let round = LEFT_HALF;

    let mut path = PathBuilder::fill();
    path.move_to(at(round, top(round)));
    path.line_to(at(width - CORNER, top(width - CORNER)));
    path.curve_to(at(width, top(width) + CORNER), at(width, top(width)));
    path.line_to(at(width, bottom(width) - CORNER));
    path.curve_to(
        at(width - CORNER, bottom(width - CORNER)),
        at(width, bottom(width)),
    );
    path.line_to(at(round, bottom(round)));
    path.curve_to(at(0.0, middle), at(0.0, bottom(0.0)));
    path.curve_to(at(round, top(round)), at(0.0, top(0.0)));
    path.close();
    path.build().ok()
}

/// The volume bar: a smooth wedge centred on the bar's middle line, thin and
/// rounded at the left and tallest at the right, filled from the left with a
/// green to red gradient. Pressing or dragging on it sets the volume from the
/// pointer's position along the bar.
fn volume_slider(
    theme: &Theme,
    volume: f32,
    muted: bool,
    track: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    // Sized from the design: 88 by 28.
    const WIDTH: f32 = 88.0;
    const HEIGHT: f32 = 28.0;

    let filled = if muted {
        0.0
    } else {
        volume_to_fraction(volume)
    };
    let (light, unfilled) = (theme.light, theme.volume_track);
    let measured = Rc::clone(track);
    let pressed = Rc::clone(track);
    let dragged = Rc::clone(track);

    div()
        .relative()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .cursor_pointer()
        // Draws the wedge, and records the bar's bounds each frame so the
        // handlers know where it is.
        .child(
            canvas(
                move |bounds, _, _| measured.set(Some(bounds)),
                move |bounds, _, window, _| {
                    let Some(base) = wedge_path(bounds.origin, WIDTH, HEIGHT) else {
                        return;
                    };
                    window.paint_path(base, unfilled);

                    // The fill is the same wedge in a gradient, cut off where the
                    // volume ends. gradients have two colours each, so it is drawn
                    // in a piece for each stretch of the design's gradient.
                    let stops = heat_stops(light);
                    for pair in stops.windows(2) {
                        let (from, to) = (pair[0], pair[1]);
                        let end = from.0.max(to.0.min(filled));
                        if end <= from.0 {
                            continue;
                        }
                        let Some(path) = wedge_path(bounds.origin, WIDTH, HEIGHT) else {
                            continue;
                        };
                        let clip = Bounds {
                            origin: point(bounds.origin.x + px(WIDTH * from.0), bounds.origin.y),
                            size: size(px(WIDTH * (end - from.0)), px(HEIGHT)),
                        };
                        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                            window.paint_path(
                                path,
                                linear_gradient(
                                    90.0,
                                    linear_color_stop(from.1, from.0),
                                    linear_color_stop(to.1, to.0),
                                ),
                            );
                        });
                    }
                },
            )
            .absolute()
            .size_full(),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(bounds) = pressed.get() {
                    this.set_volume_from(event.position.x, bounds, cx);
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && let Some(bounds) = dragged.get()
            {
                this.set_volume_from(event.position.x, bounds, cx);
                cx.notify();
            }
        }))
}

/// The settings gear in its wrapper. The wrapper's hover state is a separate
/// image, so the two are stacked and swapped on hover. While the quick
/// settings are open, the gear is drawn in the accent colour instead.
fn settings_button(open: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut gear = div()
        .id("open-settings")
        .group("settings-button")
        .relative()
        .w(px(30.))
        .h(px(32.))
        .cursor_pointer()
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.panel = panels::toggle(this.panel, Panel::Settings(Settings::Playback));
            cx.notify();
        }));

    if open {
        gear = gear.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .child(icon("ctl-settings", px(24.), gear_accent())),
        );
    } else {
        gear = gear
            .child(
                img(SETTINGS_WRAPPER.clone())
                    .absolute()
                    .size_full()
                    .group_hover("settings-button", |style| style.invisible()),
            )
            .child(
                img(SETTINGS_WRAPPER_HOVER.clone())
                    .absolute()
                    .size_full()
                    .invisible()
                    .group_hover("settings-button", |style| style.visible()),
            );
    }
    gear
}

/// The accent colour, for the gear while its panel is open.
fn gear_accent() -> Hsla {
    rgb(0xd37918).into()
}
