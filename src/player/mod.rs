//! The main player screen, from the `Player` frame in the VLC Redesign file.

mod controls;
pub mod icon;
mod menu;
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
    playing: bool,
    volume: f32,
    muted: bool,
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
            playing: false,
            volume: 0.5,
            muted: false,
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
                self.playing,
                self.volume,
                self.muted,
                &self.volume_track,
                cx,
            ))
            .children(self.menu.map(|opened| menu::overlay(theme, opened, cx)))
    }
}
