//! The main player screen, from the `Player` frame in the VLC Redesign file.

mod controls;
pub mod icon;
mod sidebar;
mod top_bar;

use gpui::{prelude::*, *};

use crate::theme::ActiveTheme;
use sidebar::Place;

/// The whole player window: top bar, sidebar beside the video, and controls.
/// It holds the sidebar's current view, so the rail icons can switch it.
pub struct PlayerView {
    sidebar: Vec<Place>,
}

impl PlayerView {
    /// Opens on the Playlists view, as in the main design.
    pub fn new() -> Self {
        Self {
            sidebar: vec![Place::Playlists],
        }
    }
}

impl Render for PlayerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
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
                    .child(div().flex_1().min_w_0().h_full().bg(theme.video_background)),
            )
            .child(controls::controls(theme))
    }
}
