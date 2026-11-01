//! The Interface page of the settings window.

use gpui::{prelude::*, *};

use super::{
    SettingsWindow,
    general::advanced_options,
    slider::{slider, stop_slider},
    widgets::*,
};
use crate::{prefs, theme::Theme};

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`InterfaceSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    CustomSkin,
    PlayInMainWindow,
    Decorations,
    CompactMode,
    SystemTray,
    StartMinimized,
    PlaylistTree,
}

pub struct InterfaceSettings {
    switches: [bool; 7],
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
                true,  // Decorations
                false, // CompactMode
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

const HIDE_CONTROLS: &[&str] = &["Never", "In fullscreen only", "Always"];
const HIDE_AFTER_LABELS: &[&str] = &["1 s", "3 s", "5 s", "10 s"];
const HIDE_AFTER_SECONDS: &[u32] = &[1, 3, 5, 10];

/// The delay before the controls hide, as a slider with a stop for each choice.
fn hide_after(theme: &Theme) -> impl IntoElement {
    let seconds = prefs::hide_after().as_secs() as u32;
    let index = HIDE_AFTER_SECONDS
        .iter()
        .position(|stop| *stop == seconds)
        .unwrap_or(1);
    stop_slider(theme, index, HIDE_AFTER_LABELS, |index| {
        prefs::set_hide_after(HIDE_AFTER_SECONDS[index])
    })
}

/// A value that steps through `choices` with − and +, and saves the one picked
/// to the settings. Unlike the engine options, a change does not restart playback.
fn pref_cycle(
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
            div()
                .id("resize-to-video")
                .cursor_pointer()
                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                    let current = crate::prefs::load().is_none_or(|prefs| prefs.resize_to_video);
                    crate::prefs::set_resize_to_video(!current);
                    cx.notify();
                }))
                .child(dropdown(
                    theme,
                    if crate::prefs::load().is_none_or(|prefs| prefs.resize_to_video) {
                        "Always"
                    } else {
                        "Never"
                    },
                )),
        ))
        .child(row(
            theme,
            "Remember window size and position",
            toggle(
                theme,
                "switch-remember-window",
                prefs::remember_window(),
                |_, window, _| {
                    prefs::set_remember_window(!prefs::remember_window());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Keep window above other windows",
            toggle(
                theme,
                "switch-keep-above",
                prefs::keep_above(),
                |_, window, cx| {
                    prefs::set_keep_above(!prefs::keep_above());
                    // Deferred, because this click is on the settings window,
                    // which the change also updates.
                    cx.defer(crate::topmost::apply_to_all);
                    window.refresh();
                },
            ),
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
            toggle(
                theme,
                "switch-file-name",
                prefs::file_name_in_title(),
                |_, window, _| {
                    prefs::set_file_name_in_title(!prefs::file_name_in_title());
                    window.refresh();
                },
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
            pref_cycle(
                theme,
                HIDE_CONTROLS,
                &prefs::hide_controls(),
                prefs::set_hide_controls,
            ),
        ))
        .child(row(theme, "Hide after", hide_after(theme)))
        .child(row_with_info(
            theme,
            "Show controls in fullscreen",
            toggle(
                theme,
                "switch-controls-fullscreen",
                prefs::show_controls_fullscreen(),
                |_, window, _| {
                    prefs::set_show_controls_fullscreen(!prefs::show_controls_fullscreen());
                    window.refresh();
                },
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
        .child(row(
            theme,
            "Popup duration",
            slider(theme, 0.4, &["0 s", "5 s", "10s"]),
        ))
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
