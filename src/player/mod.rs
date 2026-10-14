//! The main player screen, from the `Player` frame in the VLC Redesign file.

mod controls;
pub mod icon;
mod sidebar;
mod top_bar;

use gpui::{prelude::*, *};

use crate::theme::ActiveTheme;

/// The whole player window: top bar, sidebar beside the video, and controls.
#[derive(IntoElement)]
pub struct Player;

impl RenderOnce for Player {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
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
                    .child(sidebar::sidebar(theme))
                    .child(div().flex_1().min_w_0().h_full().bg(theme.video_background)),
            )
            .child(controls::controls(theme))
    }
}
