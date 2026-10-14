//! The Interface page of the settings window.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, widgets::*};
use crate::theme::Theme;

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`InterfaceSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    CustomSkin,
    PlayInMainWindow,
    RememberWindow,
    KeepAbove,
    Decorations,
    FileNameInTitle,
    CompactMode,
    ControlsInFullscreen,
    SystemTray,
    StartMinimized,
    PlaylistTree,
}

pub struct InterfaceSettings {
    switches: [bool; 11],
}

impl InterfaceSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

impl Default for InterfaceSettings {
    fn default() -> Self {
        Self {
            switches: [
                true,  // CustomSkin
                true,  // PlayInMainWindow
                true,  // RememberWindow
                false, // KeepAbove
                true,  // Decorations
                true,  // FileNameInTitle
                false, // CompactMode
                true,  // ControlsInFullscreen
                true,  // SystemTray
                false, // StartMinimized
                true,  // PlaylistTree
            ],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(skin(theme, settings, cx))
        .child(window(theme, settings, cx))
        .child(playback_controls(theme, settings, cx))
        .child(notifications(theme, settings, cx))
        .child(playlist(theme, settings, cx))
        .child(advanced_options(theme))
}

/// A toggle wired to flip `switch` on the settings window.
fn switch(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.interface.flip(which);
            cx.notify();
        }),
    )
}

fn skin(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Skin")
        .child(row_with_info(
            theme,
            "Use a custom skin",
            switch(
                theme,
                settings,
                cx,
                "switch-custom-skin",
                Switch::CustomSkin,
            ),
        ))
        .child(row_with_info(
            theme,
            "Skin file",
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .w(px(320.))
                .child(text_field(theme))
                .child(browse_button(theme)),
        ))
}

fn window(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Window")
        .child(row_with_info(
            theme,
            "Play video inside main window",
            switch(
                theme,
                settings,
                cx,
                "switch-play-in-main",
                Switch::PlayInMainWindow,
            ),
        ))
        .child(row_with_info(
            theme,
            "Resize window to fit video",
            dropdown(theme, "Never"),
        ))
        .child(row(
            theme,
            "Remember window size and position",
            switch(
                theme,
                settings,
                cx,
                "switch-remember-window",
                Switch::RememberWindow,
            ),
        ))
        .child(row_with_info(
            theme,
            "Keep window above other windows",
            switch(theme, settings, cx, "switch-keep-above", Switch::KeepAbove),
        ))
        .child(row_with_info(
            theme,
            "Show window decorations",
            switch(
                theme,
                settings,
                cx,
                "switch-decorations",
                Switch::Decorations,
            ),
        ))
        .child(row_with_info(
            theme,
            "Show the file name in the title bar",
            switch(
                theme,
                settings,
                cx,
                "switch-file-name",
                Switch::FileNameInTitle,
            ),
        ))
        .child(row_with_info(
            theme,
            "Open fullscreen on",
            dropdown(theme, "Current screen"),
        ))
}

fn playback_controls(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Playback Controls")
        .child(row_with_info(
            theme,
            "Start in compact mode",
            switch(
                theme,
                settings,
                cx,
                "switch-compact-mode",
                Switch::CompactMode,
            ),
        ))
        .child(row_with_info(
            theme,
            "Auto-hide the controls",
            dropdown(theme, "In fullscreen only"),
        ))
        .child(row(theme, "Hide after", slider(theme, 0.0)))
        .child(row_with_info(
            theme,
            "Show controls in fullscreen",
            switch(
                theme,
                settings,
                cx,
                "switch-controls-fullscreen",
                Switch::ControlsInFullscreen,
            ),
        ))
}

fn notifications(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Notifications and System Tray")
        .child(row_with_info(
            theme,
            "Show a system tray icon",
            switch(
                theme,
                settings,
                cx,
                "switch-system-tray",
                Switch::SystemTray,
            ),
        ))
        .child(row_with_info(
            theme,
            "Start minimized to the tray",
            switch(
                theme,
                settings,
                cx,
                "switch-start-minimized",
                Switch::StartMinimized,
            ),
        ))
        .child(row_with_info(
            theme,
            "Show a popup when the track changes",
            dropdown(theme, "When minimized"),
        ))
        .child(row(theme, "Popup duration", slider(theme, 0.4)))
}

fn playlist(
    theme: &Theme,
    settings: &InterfaceSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Playlist").child(row_with_info(
        theme,
        "Show the playlist as a tree",
        switch(
            theme,
            settings,
            cx,
            "switch-playlist-tree",
            Switch::PlaylistTree,
        ),
    ))
}

/// A read-only slider. `fraction` places the thumb along the track. The
/// labels mark 0 s, 5 s and 10 s.
fn slider(theme: &Theme, fraction: f32) -> impl IntoElement {
    let tick = theme.fg_disabled;

    let track = div()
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
        );

    let labels = div()
        .flex()
        .justify_between()
        .text_size(px(12.))
        .text_color(theme.fg_tertiary)
        .child("0 s")
        .child("5 s")
        .child("10s");

    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .w(px(320.))
        .child(track)
        .child(labels)
}
