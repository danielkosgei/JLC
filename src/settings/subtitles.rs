//! The Subtitles page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The exports end at the "Shadow" switch, so anything below it
//! is not built.

use gpui::{prelude::*, *};

use super::{SettingsWindow, slider::slider, widgets::*};
use crate::player::icon::icon;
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
    /// Index into MATCHING for the file name matching rule.
    file_match: usize,
    match_open: bool,
}

/// The file name matching rules, in the order the design lists them.
const MATCHING: &[&str] = &[
    "Off",
    "Any title",
    "Contains title",
    "Title with extra characters",
    "Exact title match",
];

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
            file_match: 3,
            match_open: false,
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
            match_dropdown(theme, settings, cx),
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
            segmented(theme, &["Relative", "Pixels"], 0, |_, _, _| {}),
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

/// The file name matching rule. Its list opens below it, and picking an
/// option sets the rule and closes the list.
fn match_dropdown(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    let trigger = div()
        .id("subtitle-match")
        .flex()
        .items_center()
        .justify_between()
        .w(px(320.))
        .h(px(32.))
        .px(px(14.))
        .rounded(px(4.))
        .bg(theme.settings_option)
        .cursor_pointer()
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(MATCHING[settings.file_match])
        .child(icon("settings-chevron-down", px(24.), theme.fg_secondary))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.subtitles.match_open = !this.subtitles.match_open;
            cx.notify();
        }));

    let mut column = div().relative().w(px(320.)).child(trigger);
    if settings.match_open {
        let mut list = div()
            .absolute()
            .top(px(36.))
            .left_0()
            .w(px(320.))
            .flex()
            .flex_col()
            .p(px(4.))
            .rounded(px(6.))
            .bg(theme.settings_option);

        for (index, option) in MATCHING.iter().enumerate() {
            let mut row = div()
                .id(*option)
                .flex()
                .items_center()
                .justify_between()
                .h(px(36.))
                .px(px(12.))
                .rounded(px(4.))
                .cursor_pointer()
                .text_sm()
                .text_color(theme.fg_secondary)
                .hover(|style| style.bg(theme.settings_nav_selected))
                .child(*option)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.subtitles.file_match = index;
                    this.subtitles.match_open = false;
                    cx.notify();
                }));
            if index == settings.file_match {
                row =
                    row.bg(theme.settings_nav_selected)
                        .child(icon("check", px(16.), theme.accent));
            }
            list = list.child(row);
        }
        column = column.child(list);
    }
    column
}
