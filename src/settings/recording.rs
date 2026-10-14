//! The Recording page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The export covers the whole page, so nothing is missing.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, widgets::*};
use crate::theme::Theme;

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`RecordingSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    RecordWithoutReencode,
    DiscoverCast,
    PlayLocally,
    IncludeAudio,
    IncludeVideo,
    IncludeSubtitles,
}

pub struct RecordingSettings {
    switches: [bool; 6],
}

impl RecordingSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

impl Default for RecordingSettings {
    fn default() -> Self {
        // Every switch starts ON in the design.
        Self {
            switches: [true; 6],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &RecordingSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(recording(theme, settings, cx))
        .child(casting(theme, settings, cx))
        .child(streaming(theme, settings, cx))
        .child(advanced_options(theme))
}

/// A toggle wired to flip `which` on the settings window.
fn switch(
    theme: &Theme,
    settings: &RecordingSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.recording.flip(which);
            cx.notify();
        }),
    )
}

fn recording(
    theme: &Theme,
    settings: &RecordingSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Recording")
        .child(row_with_info(
            theme,
            "Save recordings to",
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .w(px(320.))
                .child(path_field(theme, "~/Videos"))
                .child(browse_button(theme)),
        ))
        .child(row(
            theme,
            "Record without re-encoding when possible",
            switch(
                theme,
                settings,
                cx,
                "switch-record-without-reencode",
                Switch::RecordWithoutReencode,
            ),
        ))
}

fn casting(
    theme: &Theme,
    settings: &RecordingSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Casting")
        .child(row(
            theme,
            "Discover cast devices",
            switch(
                theme,
                settings,
                cx,
                "switch-discover-cast",
                Switch::DiscoverCast,
            ),
        ))
        .child(row_with_info(
            theme,
            "Cast quality",
            dropdown(theme, "Automatic"),
        ))
}

fn streaming(
    theme: &Theme,
    settings: &RecordingSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Streaming")
        .child(row(
            theme,
            "Play locally while streaming",
            switch(
                theme,
                settings,
                cx,
                "switch-play-locally",
                Switch::PlayLocally,
            ),
        ))
        .child(row(
            theme,
            "Include audio",
            switch(
                theme,
                settings,
                cx,
                "switch-include-audio",
                Switch::IncludeAudio,
            ),
        ))
        .child(row(
            theme,
            "Include video",
            switch(
                theme,
                settings,
                cx,
                "switch-include-video",
                Switch::IncludeVideo,
            ),
        ))
        .child(row(
            theme,
            "include subtitles",
            switch(
                theme,
                settings,
                cx,
                "switch-include-subtitles",
                Switch::IncludeSubtitles,
            ),
        ))
        .child(row_with_info(
            theme,
            "Encoding preset",
            dropdown(theme, "Medium"),
        ))
        .child(row_with_info(theme, "Tuning", dropdown(theme, "None")))
}

/// The save path field. It is 210px wide, so it is narrower than the 320px
/// fields on other pages.
fn path_field(theme: &Theme, path: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(210.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(path)
}
