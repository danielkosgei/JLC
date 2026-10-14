//! The Playback page of the settings window.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, slider::slider, widgets::*};
use crate::theme::Theme;

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`PlaybackSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    StartPlaying,
    PauseOtherAudio,
    Shuffle,
    StopAfterEach,
    SeekPrecisely,
    ShowThumbnail,
    LoadMatchingMkv,
}

pub struct PlaybackSettings {
    switches: [bool; 7],
}

impl PlaybackSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        // Every switch starts ON in the design.
        Self {
            switches: [true; 7],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(startup(theme, settings, cx))
        .child(tracks(theme))
        .child(order(theme, settings, cx))
        .child(seeking(theme, settings, cx))
        .child(files_and_discs(theme, settings, cx))
        .child(advanced_options(theme))
}

/// A toggle wired to flip `which` on the settings window.
fn switch(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.playback.flip(which);
            cx.notify();
        }),
    )
}

fn startup(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Startup")
        .child(row_with_info(
            theme,
            "Continue where you left off",
            dropdown(theme, "Always"),
        ))
        .child(row_with_info(
            theme,
            "Start playing as soon as a file opens",
            switch(
                theme,
                settings,
                cx,
                "switch-start-playing",
                Switch::StartPlaying,
            ),
        ))
        .child(row(
            theme,
            "Default playback speed",
            slider(
                theme,
                0.43,
                &["0.25", "0.5", "0.75", "1", "1.25", "1.5", "1.75", "2"],
            ),
        ))
        .child(row_with_info(
            theme,
            "Pause when another app uses audio",
            switch(
                theme,
                settings,
                cx,
                "switch-pause-other-audio",
                Switch::PauseOtherAudio,
            ),
        ))
}

fn tracks(theme: &Theme) -> impl IntoElement {
    section(theme, "Tracks")
        .child(row_with_info(
            theme,
            "Preferred video quality",
            dropdown(theme, "Best available"),
        ))
        .child(row_with_info(
            theme,
            "Preferred menu language",
            dropdown(theme, "English"),
        ))
        .child(row_with_info(
            theme,
            "Default audio track",
            value_field(theme, "1"),
        ))
        .child(row_with_info(
            theme,
            "Default subtitle track",
            value_field(theme, "1"),
        ))
}

fn order(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Order")
        .child(row_with_info(theme, "Repeat", dropdown(theme, "Off")))
        .child(row_with_info(
            theme,
            "Shuffle",
            switch(theme, settings, cx, "switch-shuffle", Switch::Shuffle),
        ))
        .child(row_with_info(
            theme,
            "Stop after each item",
            switch(
                theme,
                settings,
                cx,
                "switch-stop-after-each",
                Switch::StopAfterEach,
            ),
        ))
        .child(row_with_info(
            theme,
            "When playback finishes",
            dropdown(theme, "Stop"),
        ))
}

fn seeking(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Seeking")
        .child(row_with_info(
            theme,
            "Seek precisely",
            switch(
                theme,
                settings,
                cx,
                "switch-seek-precisely",
                Switch::SeekPrecisely,
            ),
        ))
        .child(row_with_info(
            theme,
            "Show thumbnail while scrubbing",
            switch(
                theme,
                settings,
                cx,
                "switch-show-thumbnail",
                Switch::ShowThumbnail,
            ),
        ))
}

fn files_and_discs(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Files & Discs")
        .child(row_with_info(
            theme,
            "Default optical drive",
            dropdown(theme, "-"),
        ))
        .child(row_with_info(
            theme,
            "Repair damaged AVI files",
            dropdown(theme, "Ask"),
        ))
        .child(row_with_info(
            theme,
            "Load matching .mkv files from the same folder",
            switch(
                theme,
                settings,
                cx,
                "switch-load-mkv",
                Switch::LoadMatchingMkv,
            ),
        ))
}

/// A 320px field showing a value. It is not editable yet.
fn value_field(theme: &Theme, value: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(320.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(value)
}
