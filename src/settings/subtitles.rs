//! The Subtitles page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The exports end at the "Shadow" switch, so anything below it
//! is not built.

use gpui::{prelude::*, *};

use super::{SettingsWindow, slider::slider, widgets::*};
use crate::theme::Theme;

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`SubtitleSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    EnableSubtitles,
    LoadAutomatically,
    Bold,
    Shadow,
}

pub struct SubtitleSettings {
    switches: [bool; 4],
}

impl SubtitleSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

impl Default for SubtitleSettings {
    fn default() -> Self {
        Self {
            switches: [
                true,  // EnableSubtitles
                true,  // LoadAutomatically
                false, // Bold
                true,  // Shadow
            ],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(tracks_and_languages(theme, settings, cx))
        .child(loading(theme, settings, cx))
        .child(appearance(theme, settings, cx))
}

/// A toggle wired to flip `which` on the settings window.
fn switch(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.subtitles.flip(which);
            cx.notify();
        }),
    )
}

fn tracks_and_languages(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Tracks & Languages")
        .child(row_with_info(
            theme,
            "Enable subtitles",
            switch(
                theme,
                settings,
                cx,
                "switch-enable-subtitles",
                Switch::EnableSubtitles,
            ),
        ))
        .child(row_with_info(
            theme,
            "Preferred language",
            dropdown(theme, "System language"),
        ))
        .child(row_with_info(
            theme,
            "Text encoding",
            dropdown(theme, "Automatic"),
        ))
}

fn loading(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Loading Subtitles")
        .child(row_with_info(
            theme,
            "Load subtitle files automatically",
            switch(
                theme,
                settings,
                cx,
                "switch-load-automatically",
                Switch::LoadAutomatically,
            ),
        ))
        .child(row_with_info(
            theme,
            "File name matching",
            dropdown(theme, "Title with extra characters"),
        ))
}

fn appearance(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Appearance")
        .child(row_with_info(
            theme,
            "Font",
            value_field(theme, "System, sans-serif"),
        ))
        .child(row_with_info(
            theme,
            "Size values",
            segmented(theme, &["Relative", "Pixels"], 0),
        ))
        .child(row(theme, "Font size", dropdown(theme, "Automatic")))
        .child(row(
            theme,
            "Bold",
            switch(theme, settings, cx, "switch-bold", Switch::Bold),
        ))
        .child(row(
            theme,
            "Text color",
            color_field(theme, "#FFFFFF", theme.white),
        ))
        .child(row(
            theme,
            "Text opacity",
            slider(theme, 0.5, &["0%", "50%", "100%"]),
        ))
        .child(row(theme, "Outline thickness", dropdown(theme, "Normal")))
        .child(row(
            theme,
            "Outline color",
            color_field(theme, "#000000", theme.black),
        ))
        .child(row(
            theme,
            "Shadow",
            switch(theme, settings, cx, "switch-shadow", Switch::Shadow),
        ))
}

/// A 320px field showing a hex colour, with a swatch of that colour on the right.
fn color_field(theme: &Theme, hex: &'static str, swatch: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w(px(320.))
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_bright)
        .child(hex)
        .child(div().size(px(16.)).rounded(px(2.)).bg(swatch))
}
