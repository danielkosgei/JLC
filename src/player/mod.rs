//! The main player screen, from the `Player` frame in the VLC Redesign file.

mod browser;
mod controls;
mod effects;
pub mod icon;
mod menu;
mod panels;
mod sidebar;
mod top_bar;

use gpui::{prelude::*, *};

use std::{cell::Cell, rc::Rc};

use crate::theme::{ActiveTheme, Theme};
use menu::{Kind, Opened};
use sidebar::Place;

/// The whole player window: top bar, sidebar beside the video, and controls.
/// It holds the sidebar's current view, so the rail icons can switch it.
pub struct PlayerView {
    sidebar: Vec<Place>,
    menu: Option<Opened>,
    /// Volume from 0.0 (silent) to 1.0 (full).
    bar: controls::Bar,
    playing: bool,
    volume: f32,
    muted: bool,
    /// Whether the seek bar shows the subtitle timeline.
    subtitle_timeline: bool,
    /// The panel open above the controls bar, if any.
    panel: Option<panels::Panel>,
    /// The expanded effect section in the quick-settings panel, if any.
    effect: Option<effects::Effect>,
    /// The dropdown whose option list is open in the quick-settings panel.
    open_select: Option<panels::Select>,
    /// Whether the sidebar is shown.
    sidebar_open: bool,
    /// Whether the top bar, sidebar and controls are hidden.
    hide_ui: bool,
    /// Whether the library browser fills the main area instead of the video.
    browse: bool,
    /// Whether a video has been started, so the miniplayer has something to show.
    loaded: bool,
    /// Whether the miniplayer shows its queue.
    mini_queue: bool,
    /// Whether the browser lists rows instead of cards.
    list_mode: bool,
    volume_track: controls::TrackBounds,
}

impl PlayerView {
    /// Sets the volume from a pointer position along the volume bar.
    fn set_volume_from(&mut self, x: Pixels, bounds: Bounds<Pixels>) {
        self.volume = ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        self.muted = false;
    }

    /// Opens on the Playlists view, as in the main design.
    pub fn new() -> Self {
        Self {
            sidebar: vec![Place::Playlists],
            menu: None,
            bar: controls::Bar::Standard,
            playing: false,
            volume: 0.5,
            muted: false,
            subtitle_timeline: false,
            panel: None,
            effect: None,
            open_select: None,
            sidebar_open: true,
            hide_ui: false,
            browse: false,
            loaded: false,
            mini_queue: false,
            list_mode: false,
            volume_track: Rc::new(Cell::new(None)),
        }
    }
}

impl Render for PlayerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        // With the interface hidden, only the video fills the window. A click
        // brings the interface back.
        if self.hide_ui {
            return div()
                .relative()
                .size_full()
                .bg(theme.video_background)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, _, cx| {
                        this.hide_ui = false;
                        cx.notify();
                    }),
                );
        }

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .child(top_bar::top_bar(theme, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .when(self.sidebar_open, |row| {
                        row.child(sidebar::sidebar(theme, &self.sidebar, cx))
                    })
                    .child(if self.browse {
                        let place = self.sidebar[self.sidebar.len() - 1];
                        browser::browser(theme, place, self.list_mode, cx).into_any_element()
                    } else {
                        video_area(theme, self.bar, cx).into_any_element()
                    }),
            )
            .when(!self.browse, |root| {
                root.child(controls::controls(
                    theme,
                    controls::BarState {
                        bar: self.bar,
                        playing: self.playing,
                        volume: self.volume,
                        muted: self.muted,
                        timeline: self.subtitle_timeline,
                        panel: self.panel,
                    },
                    &self.volume_track,
                    cx,
                ))
            })
            .children(self.panel.map(|panel| {
                panels::panel(
                    theme,
                    panel,
                    self.subtitle_timeline,
                    self.effect,
                    self.open_select,
                    cx,
                )
            }))
            .when(self.browse && self.loaded, |root| {
                root.child(browser::mini(
                    theme,
                    self.mini_queue,
                    self.bar == controls::Bar::Music,
                    self.playing,
                    self.list_mode,
                    cx,
                ))
            })
            .children(
                self.menu
                    .map(|opened| menu::overlay(theme, opened, self.list_mode, cx)),
            )
    }
}

/// The area beside the sidebar. In music mode it shows the album art and the
/// track name. Right-clicking it opens the video menu.
fn video_area(theme: &Theme, bar: controls::Bar, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut area = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .bg(theme.video_background)
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.menu = Some(Opened {
                    kind: Kind::Video,
                    position: event.position,
                });
                cx.notify();
            }),
        );

    if bar == controls::Bar::Music {
        area = area
            .child(div().size(px(360.)).rounded(px(8.)).bg(gpui::rgb(0x000000)))
            .child(
                div()
                    .pt(px(24.))
                    .text_size(px(18.))
                    .text_color(theme.fg_primary)
                    .child("untangle - juxtopposed"),
            );
    }
    area
}
