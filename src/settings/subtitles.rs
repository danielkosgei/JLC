//! The Subtitles page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The values are saved to settings.toml, and the engine restarts
//! when one changes so the new subtitle options apply.

use gpui::{prelude::*, *};

use super::{SettingsWindow, widgets::*};
use crate::{options::Options, player::icon::icon, prefs, theme::Theme};

/// The file name matching rule, and whether its list is open. The other values
/// on this page are saved in settings.toml.
pub struct SubtitleSettings {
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

const LANGUAGES: &[&str] = &[
    "System language",
    "English",
    "French",
    "German",
    "Spanish",
    "Japanese",
];
const ENCODINGS: &[&str] = &["Automatic", "UTF-8", "Windows-1252", "ISO-8859-1"];
const FONTS: &[&str] = &[
    "System, sans-serif",
    "Arial",
    "Segoe UI",
    "Verdana",
    "Georgia",
];
const SIZES: &[&str] = &["Automatic", "12", "16", "24", "32", "48"];
const COLOURS: &[&str] = &[
    "#ffffff", "#ffff00", "#00ff00", "#00ffff", "#ff00ff", "#ff0000",
];
const OUTLINE_COLOURS: &[&str] = &["#000000", "#ffffff", "#ffff00", "#ff0000"];
const OPACITIES: &[&str] = &["100%", "75%", "50%", "25%"];

impl Default for SubtitleSettings {
    fn default() -> Self {
        Self {
            file_match: 3,
            match_open: false,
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
        .child(tracks_and_languages(theme))
        .child(loading(theme, settings, cx))
        .child(appearance(theme))
}

/// A switch that saves to the options. Turning it restarts the engine, so the
/// change applies at once.
pub fn option_toggle(
    theme: &Theme,
    id: &'static str,
    on: bool,
    set: fn(&mut Options, bool),
) -> impl IntoElement {
    toggle(theme, id, on, move |_, window, cx| {
        prefs::update(|saved| set(&mut saved.options, !on));
        crate::engine::restart(cx);
        window.refresh();
    })
}

/// A value that steps through `choices` with − and +, and saves the one picked.
pub fn option_cycle(
    theme: &Theme,
    choices: &'static [&'static str],
    current: &str,
    set: fn(&mut Options, &'static str),
) -> impl IntoElement {
    let index = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0);
    stepper(
        theme,
        choices.as_ptr() as u64,
        choices[index].to_string(),
        move |step, window, cx| {
            let next = (index as i32 + step).clamp(0, choices.len() as i32 - 1) as usize;
            prefs::update(|saved| set(&mut saved.options, choices[next]));
            crate::engine::restart(cx);
            window.refresh();
        },
    )
}

fn tracks_and_languages(theme: &Theme) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    let language = if options.subtitle_language.is_empty() {
        LANGUAGES[0]
    } else {
        options.subtitle_language.as_str()
    };
    section(theme, "Tracks & Languages")
        .child(row_with_info(
            theme,
            "Enable subtitles",
            option_toggle(
                theme,
                "switch-enable-subtitles",
                options.subtitles_enabled,
                |options, on| options.subtitles_enabled = on,
            ),
        ))
        .child(row_with_info(
            theme,
            "Preferred language",
            option_cycle(theme, LANGUAGES, language, |options, value| {
                options.subtitle_language = if value == LANGUAGES[0] {
                    String::new()
                } else {
                    value.to_string()
                };
            }),
        ))
        .child(row_with_info(
            theme,
            "Text encoding",
            option_cycle(
                theme,
                ENCODINGS,
                &options.subtitle_encoding,
                |options, value| options.subtitle_encoding = value.to_string(),
            ),
        ))
}

fn loading(
    theme: &Theme,
    settings: &SubtitleSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    section(theme, "Loading Subtitles")
        .child(row_with_info(
            theme,
            "Load subtitle files automatically",
            option_toggle(
                theme,
                "switch-load-automatically",
                options.subtitle_autoload,
                |options, on| options.subtitle_autoload = on,
            ),
        ))
        .child(row_with_info(
            theme,
            "File name matching",
            match_dropdown(theme, settings, cx),
        ))
}

fn appearance(theme: &Theme) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    let font = if options.subtitle_font.is_empty() {
        FONTS[0]
    } else {
        options.subtitle_font.as_str()
    };
    let size = if options.subtitle_font_size == 0 {
        SIZES[0].to_string()
    } else {
        options.subtitle_font_size.to_string()
    };
    let opacity = format!("{}%", options.subtitle_opacity);
    section(theme, "Appearance")
        .child(row_with_info(
            theme,
            "Font",
            option_cycle(theme, FONTS, font, |options, value| {
                options.subtitle_font = if value == FONTS[0] {
                    String::new()
                } else {
                    value.to_string()
                };
            }),
        ))
        .child(row_with_info(
            theme,
            "Size values",
            segmented(theme, &["Relative", "Pixels"], 0, |_, _, _| {}),
        ))
        .child(row(
            theme,
            "Font size",
            option_cycle(theme, SIZES, &size, |options, value| {
                options.subtitle_font_size = value.parse().unwrap_or(0);
            }),
        ))
        .child(row(
            theme,
            "Bold",
            option_toggle(
                theme,
                "switch-bold",
                options.subtitle_bold,
                |options, on| options.subtitle_bold = on,
            ),
        ))
        .child(row(
            theme,
            "Text color",
            option_cycle(
                theme,
                COLOURS,
                &options.subtitle_colour,
                |options, value| options.subtitle_colour = value.to_string(),
            ),
        ))
        .child(row(
            theme,
            "Text opacity",
            option_cycle(theme, OPACITIES, &opacity, |options, value| {
                options.subtitle_opacity = value.trim_end_matches('%').parse().unwrap_or(100)
            }),
        ))
        .child(row(theme, "Outline thickness", dropdown(theme, "Normal")))
        .child(row(
            theme,
            "Outline color",
            option_cycle(
                theme,
                OUTLINE_COLOURS,
                &options.subtitle_outline_colour,
                |options, value| options.subtitle_outline_colour = value.to_string(),
            ),
        ))
        .child(row(
            theme,
            "Shadow",
            option_toggle(
                theme,
                "switch-shadow",
                options.subtitle_shadow,
                |options, on| options.subtitle_shadow = on,
            ),
        ))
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
