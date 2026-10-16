//! The app's colors, stored as a gpui global and read via [`ActiveTheme`].
//!
//! The colours, sizes, corner radii and font come from the settings file (see
//! [`config`]). The built-in values are the Gruvbox palette, the dark theme is
//! Gruvbox Dark Hard and the light theme is Gruvbox Light Hard. The accent colour
//! is one of the swatches in the file. The file is re-read as it changes.

pub mod config;

use std::time::{Duration, SystemTime};

use gpui::{App, AsyncApp, Global, Hsla, Window, WindowAppearance};

use crate::prefs::{self, Prefs};
pub use config::{Accents, Font, Palette, Shapes, Sizes, Typography, parse_color};

/// The colours and sizes of the app. Read it with [`ActiveTheme`].
pub struct Theme {
    pub background: Hsla,
    pub border: Hsla,
    pub top_bar_background: Hsla,
    pub controls_background: Hsla,
    pub rail_background: Hsla,
    pub sidebar_background: Hsla,
    pub video_background: Hsla,
    pub seek_track: Hsla,
    pub hover: Hsla,
    pub volume_track: Hsla,
    pub accent_text: Hsla,
    pub fg_bright: Hsla,
    pub fg_heading: Hsla,
    pub fg_primary: Hsla,
    pub fg_secondary: Hsla,
    pub fg_tertiary: Hsla,
    pub fg_disabled: Hsla,
    pub divider: Hsla,
    pub settings_header: Hsla,
    pub settings_search: Hsla,
    pub settings_nav_panel: Hsla,
    pub settings_nav_selected: Hsla,
    pub settings_field: Hsla,
    pub settings_option: Hsla,
    pub menu_background: Hsla,
    pub settings_button: Hsla,
    pub toggle_off_knob: Hsla,
    pub white: Hsla,
    pub black: Hsla,
    pub seek_played: Hsla,
    pub accent: Hsla,
    pub accent_dim: Hsla,
    pub accent_swatches: [Hsla; 9],
    /// Whether this is the light theme.
    pub light: bool,
    pub sizes: Sizes,
    pub shapes: Shapes,
    pub typography: Typography,
    pub font: Font,
}

impl Global for Theme {}

impl Theme {
    /// A light or dark theme with the given accent colour, from the saved settings.
    pub fn new(light: bool, accent: Hsla, saved: &Prefs) -> Self {
        let (palette, built_in) = if light {
            (&saved.colors.light, Palette::light())
        } else {
            (&saved.colors.dark, Palette::dark())
        };
        let colour = |own: &Option<String>, fallback: &Option<String>| {
            own.as_deref()
                .and_then(parse_color)
                .or_else(|| fallback.as_deref().and_then(parse_color))
                .unwrap_or_default()
        };
        let accent_dim = Hsla {
            l: accent.l * 0.8,
            ..accent
        };
        let seek_played = match palette.seek_played.as_deref().and_then(parse_color) {
            Some(color) => color,
            None if light => Hsla {
                s: accent.s * 0.55,
                l: 0.72,
                ..accent
            },
            None => accent,
        };
        Self {
            light,
            accent,
            accent_dim,
            seek_played,
            accent_swatches: std::array::from_fn(|i| {
                saved
                    .accents
                    .swatches
                    .get(i)
                    .and_then(|swatch| parse_color(swatch))
                    .unwrap_or(accent)
            }),
            sizes: saved.sizes.clone(),
            shapes: saved.shapes.clone(),
            typography: saved.typography.clone(),
            font: saved.font.clone(),
            background: colour(&palette.background, &built_in.background),
            border: colour(&palette.border, &built_in.border),
            top_bar_background: colour(&palette.top_bar_background, &built_in.top_bar_background),
            controls_background: colour(
                &palette.controls_background,
                &built_in.controls_background,
            ),
            rail_background: colour(&palette.rail_background, &built_in.rail_background),
            sidebar_background: colour(&palette.sidebar_background, &built_in.sidebar_background),
            video_background: colour(&palette.video_background, &built_in.video_background),
            seek_track: colour(&palette.seek_track, &built_in.seek_track),
            hover: colour(&palette.hover, &built_in.hover),
            volume_track: colour(&palette.volume_track, &built_in.volume_track),
            accent_text: colour(&palette.accent_text, &built_in.accent_text),
            fg_bright: colour(&palette.fg_bright, &built_in.fg_bright),
            fg_heading: colour(&palette.fg_heading, &built_in.fg_heading),
            fg_primary: colour(&palette.fg_primary, &built_in.fg_primary),
            fg_secondary: colour(&palette.fg_secondary, &built_in.fg_secondary),
            fg_tertiary: colour(&palette.fg_tertiary, &built_in.fg_tertiary),
            fg_disabled: colour(&palette.fg_disabled, &built_in.fg_disabled),
            divider: colour(&palette.divider, &built_in.divider),
            settings_header: colour(&palette.settings_header, &built_in.settings_header),
            settings_search: colour(&palette.settings_search, &built_in.settings_search),
            settings_nav_panel: colour(&palette.settings_nav_panel, &built_in.settings_nav_panel),
            settings_nav_selected: colour(
                &palette.settings_nav_selected,
                &built_in.settings_nav_selected,
            ),
            settings_field: colour(&palette.settings_field, &built_in.settings_field),
            settings_option: colour(&palette.settings_option, &built_in.settings_option),
            menu_background: colour(&palette.menu_background, &built_in.menu_background),
            settings_button: colour(&palette.settings_button, &built_in.settings_button),
            toggle_off_knob: colour(&palette.toggle_off_knob, &built_in.toggle_off_knob),
            white: colour(&palette.white, &built_in.white),
            black: colour(&palette.black, &built_in.black),
        }
    }
}

/// The accent colour at a swatch index, from the saved swatches.
pub fn accent(saved: &Prefs, index: usize) -> Hsla {
    let swatches = &saved.accents.swatches;
    let swatch = swatches
        .get(index.min(swatches.len().saturating_sub(1)))
        .and_then(|swatch| parse_color(swatch));
    swatch.unwrap_or_else(|| parse_color(&Accents::default().swatches[0]).unwrap_or_default())
}

/// Whether the theme choice (0 Light, 1 Dark, 2 System) is light right now.
fn is_light(choice: usize, cx: &App) -> bool {
    match choice {
        0 => true,
        1 => false,
        _ => matches!(
            cx.window_appearance(),
            WindowAppearance::Light | WindowAppearance::VibrantLight
        ),
    }
}

/// Sets the theme and redraws every window, so the change shows at once.
pub fn apply(cx: &mut App, choice: usize, accent_index: usize) {
    let saved = prefs::load().unwrap_or_default();
    let light = is_light(choice, cx);
    let accent = accent(&saved, accent_index);
    cx.set_global(Theme::new(light, accent, &saved));
    cx.refresh_windows();
}

/// Chooses the theme (0 Light, 1 Dark, 2 System), saves it and applies it.
pub fn set_choice(cx: &mut App, choice: usize) {
    prefs::set_theme(choice);
    let saved = prefs::load().unwrap_or_default();
    apply(cx, choice, saved.accent);
}

/// Chooses the accent swatch, saves it and applies it.
pub fn set_accent(cx: &mut App, index: usize) {
    prefs::set_accent(index);
    let saved = prefs::load().unwrap_or_default();
    apply(cx, saved.theme, index);
}

/// Follows the operating system's light or dark setting while the theme is System.
/// The subscription lives as long as the window.
pub fn follow_system(window: &Window) {
    window
        .observe_window_appearance(|_, cx| {
            if prefs::load().is_some_and(|saved| saved.theme == 2) {
                let saved = prefs::load().unwrap_or_default();
                apply(cx, saved.theme, saved.accent);
            }
        })
        .detach();
}

/// Applies the saved theme, or the default if the setup has not finished.
pub fn init(cx: &mut App) {
    let saved = prefs::load().unwrap_or_default();
    apply(cx, saved.theme, saved.accent);
}

/// Re-reads the settings file as it changes, so edits show while the app runs.
/// The file is checked once a second. A file that doesn't parse is ignored until
/// it does.
pub fn watch(cx: &mut App) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        let mut seen = modified();
        loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let now = modified();
            if now == seen {
                continue;
            }
            seen = now;
            let Some(saved) = prefs::load() else {
                continue;
            };
            if cx
                .update(|cx| apply(cx, saved.theme, saved.accent))
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}

fn modified() -> Option<SystemTime> {
    prefs::path()?.metadata().ok()?.modified().ok()
}

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}
