use std::{
    cell::Cell,
    rc::Rc,
    sync::{Arc, LazyLock},
};

use gpui::{prelude::*, *};

use super::{PlayerView, icon::icon};
use crate::theme::Theme;

const HEIGHT: Pixels = px(54.);

// Full-colour SVGs from the design. They are drawn as exported, not tinted.
static PLAY_BUTTON: LazyLock<Arc<Image>> =
    LazyLock::new(|| svg_image(include_bytes!("../../assets/icons/vlc/play-button.svg")));
static PAUSE_BUTTON: LazyLock<Arc<Image>> =
    LazyLock::new(|| svg_image(include_bytes!("../../assets/icons/vlc/pause-button.svg")));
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

/// Transport controls, seek bar and volume at the bottom of the window.
/// The seek position and times are placeholders until playback is wired up.
pub fn controls(
    theme: &Theme,
    playing: bool,
    volume: f32,
    muted: bool,
    track: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(20.))
        .w_full()
        .h(HEIGHT)
        .px(px(20.))
        .py(px(11.))
        .bg(theme.controls_background)
        .child(transport(theme, playing, cx))
        .child(seek_bar(theme))
        .child(volume_and_extras(theme, volume, muted, track, cx))
}

fn transport(theme: &Theme, playing: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    let button = if playing {
        PAUSE_BUTTON.clone()
    } else {
        PLAY_BUTTON.clone()
    };

    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_none()
        .child(icon("prev", px(24.), theme.fg_primary))
        .child(
            div()
                .id("play-pause")
                .cursor_pointer()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.playing = !this.playing;
                    cx.notify();
                }))
                .child(img(button).w(px(54.)).h(px(28.))),
        )
        .child(icon("next", px(24.), theme.fg_primary))
}

fn seek_bar(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_1()
        .min_w_0()
        .child(time_label(theme, "00:02:10"))
        .child(
            div()
                .relative()
                .flex_1()
                .h(px(28.))
                .rounded(px(6.))
                .bg(theme.seek_track)
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(px(2.))
                        .h(px(24.))
                        .w(relative(0.3))
                        .rounded(px(4.))
                        .bg(theme.seek_played),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(relative(0.3))
                        .h(px(24.))
                        .w(px(8.))
                        .rounded(px(4.))
                        .bg(theme.accent),
                ),
        )
        .child(time_label(theme, "00:25:40"))
}

fn time_label(theme: &Theme, text: &'static str) -> impl IntoElement {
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
        .child(text)
}

fn volume_and_extras(
    theme: &Theme,
    volume: f32,
    muted: bool,
    track: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_none()
        .child(mute_button(theme, muted, cx))
        .child(volume_slider(theme, volume, muted, track, cx))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .ml(px(8.))
                .child(icon("ctl-audio", px(24.), theme.fg_primary))
                .child(icon("ctl-subtitles", px(24.), theme.fg_primary))
                .child(settings_button())
                .child(icon("ctl-queue", px(24.), theme.fg_primary)),
        )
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
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.muted = !this.muted;
                cx.notify();
            }),
        )
}

/// The volume bar. Pressing or dragging on it sets the volume from the
/// pointer's position along the bar.
fn volume_slider(
    theme: &Theme,
    volume: f32,
    muted: bool,
    track: &TrackBounds,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let fill = if muted { 0.0 } else { volume };
    let measured = Rc::clone(track);
    let pressed = Rc::clone(track);
    let dragged = Rc::clone(track);

    div()
        .relative()
        .w(px(88.))
        .h(px(6.))
        .rounded(px(3.))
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
                .top_0()
                .left_0()
                .h_full()
                .w(relative(fill))
                .rounded(px(3.))
                .bg(theme.volume_fill),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if let Some(bounds) = pressed.get() {
                    this.set_volume_from(event.position.x, bounds);
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && let Some(bounds) = dragged.get()
            {
                this.set_volume_from(event.position.x, bounds);
                cx.notify();
            }
        }))
}

/// The settings gear in its wrapper. The wrapper's hover state is a separate
/// image, so the two are stacked and swapped on hover.
fn settings_button() -> impl IntoElement {
    div()
        .id("open-settings")
        .group("settings-button")
        .relative()
        .w(px(30.))
        .h(px(32.))
        .cursor_pointer()
        .on_click(|_, _, cx| crate::settings::open_window(cx))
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
        )
}
