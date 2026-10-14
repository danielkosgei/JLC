//! The main player screen, from the `Player` frame in the VLC Redesign file.

mod controls;
pub mod icon;
mod menu;
mod panels;
mod sidebar;
mod top_bar;

use gpui::{prelude::*, *};

use std::{cell::Cell, rc::Rc};

use crate::theme::ActiveTheme;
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
            volume_track: Rc::new(Cell::new(None)),
        }
    }
}

impl Render for PlayerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .child(top_bar::top_bar(theme))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(sidebar::sidebar(theme, &self.sidebar, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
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
                            ),
                    ),
            )
            .child(controls::controls(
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
            .children(
                self.panel
                    .map(|panel| panels::panel(theme, panel, self.subtitle_timeline, cx)),
            )
            .children(self.menu.map(|opened| menu::overlay(theme, opened, cx)))
    }
}
