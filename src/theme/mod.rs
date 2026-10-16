//! The app's colors, stored as a gpui global and read via [`ActiveTheme`].
//!
//! The layout of the colours follows the VLC Redesign Figma file, drawn in the
//! Gruvbox palette: the dark theme is Gruvbox Dark Hard and the light theme is
//! Gruvbox Light Hard, as in the template. The accent colour can be any of the
//! nine Gruvbox swatches.

use gpui::{App, Global, Hsla, Rgba, WindowAppearance, rgb, rgba};

use crate::prefs;

/// The nine accent swatches: Gruvbox's orange, red, yellow, green, aqua, blue,
/// purple and magenta, and its gray.
const ACCENTS: [u32; 9] = [
    0xfe8019, 0xfb4934, 0xfabd2f, 0xb8bb26, 0x8ec07c, 0x83a598, 0xd3869b, 0xb16286, 0x928374,
];

pub struct Theme {
    pub background: Hsla,
    pub border: Hsla,
    pub top_bar_background: Hsla,
    pub controls_background: Hsla,
    pub rail_background: Hsla,
    pub sidebar_background: Hsla,
    pub video_background: Hsla,
    pub seek_track: Hsla,
    pub seek_played: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    /// Whether this is the light theme.
    pub light: bool,
    /// The unfilled part of the volume bar.
    pub volume_track: Hsla,
    pub accent_dim: Hsla,
    pub accent_text: Hsla,
    pub accent_swatches: [Hsla; 9],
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
    /// The background of the context menus.
    pub menu_background: Hsla,
    pub settings_button: Hsla,
    pub toggle_off_knob: Hsla,
    pub white: Hsla,
    pub black: Hsla,
}

impl Global for Theme {}

impl Theme {
    /// A light or dark theme with the given accent colour.
    pub fn new(light: bool, accent: Hsla) -> Self {
        let accent_dim = Hsla {
            l: accent.l * 0.8,
            ..accent
        };

        if light {
            Self {
                background: hex(0xf9f5d7),
                border: hex(0xbdae93),
                top_bar_background: hex(0xf9f5d7),
                controls_background: hex(0xebdbb2),
                rail_background: hex(0xebdbb2),
                sidebar_background: rgba(0xd5c4a1f2).into(),
                video_background: hex(0x000000),
                seek_track: hex(0xd5c4a1),
                // A pale tint of the accent for the played part of the bar.
                seek_played: Hsla {
                    s: accent.s * 0.55,
                    l: 0.72,
                    ..accent
                },
                hover: hex(0xd5c4a1),
                accent,
                light: true,
                volume_track: hex(0xa89984),
                accent_dim,
                accent_text: hex(0xfbf1c7),
                accent_swatches: swatches(),
                fg_bright: hex(0x282828),
                fg_heading: hex(0x282828),
                fg_primary: hex(0x3c3836),
                fg_secondary: hex(0x504945),
                fg_tertiary: hex(0x7c6f64),
                fg_disabled: hex(0xa89984),
                divider: hex(0xbdae93),
                settings_header: hex(0xebdbb2),
                settings_search: hex(0xf2e5bc),
                settings_nav_panel: rgba(0xf2e5bcf2).into(),
                settings_nav_selected: hex(0xd5c4a1),
                settings_field: hex(0xfbf1c7),
                settings_option: hex(0xebdbb2),
                menu_background: hex(0xebdbb2),
                settings_button: rgba(0xebdbb2f2).into(),
                toggle_off_knob: hex(0xa89984),
                white: hex(0xffffff),
                black: hex(0x000000),
            }
        } else {
            Self {
                background: hex(0x1d2021),
                border: hex(0x504945),
                top_bar_background: hex(0x1d2021),
                controls_background: hex(0x282828),
                rail_background: hex(0x1d2021),
                sidebar_background: rgba(0x1d2021f2).into(),
                video_background: hex(0x000000),
                seek_track: hex(0x282828),
                // The accent itself for the played part of the bar, so it stands out
                // from the track.
                seek_played: accent,
                // The design uses a green-to-yellow gradient here; a flat colour
                // until the gradient stops are read from Figma.
                // Not in the design's variables. Picked to sit between the
                // sidebar and rail backgrounds.
                hover: hex(0x3c3836),
                accent,
                light: false,
                volume_track: hex(0x282828),
                accent_dim,
                accent_text: hex(0x1d2021),
                accent_swatches: swatches(),
                fg_bright: hex(0xfbf1c7),
                fg_heading: hex(0xebdbb2),
                fg_primary: hex(0xbdae93),
                fg_secondary: hex(0xa89984),
                fg_tertiary: hex(0x7c6f64),
                fg_disabled: hex(0x504945),
                divider: hex(0x3c3836),
                settings_header: hex(0x1d2021),
                settings_search: hex(0x282828),
                settings_nav_panel: rgba(0x282828f2).into(),
                settings_nav_selected: hex(0x3c3836),
                settings_field: hex(0x1d2021),
                settings_option: hex(0x282828),
                menu_background: hex(0x1d2021),
                settings_button: rgba(0x282828f2).into(),
                toggle_off_knob: hex(0x665c54),
                white: hex(0xffffff),
                black: hex(0x000000),
            }
        }
    }
}

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

fn swatches() -> [Hsla; 9] {
    ACCENTS.map(hex)
}

/// The accent colour for a swatch index.
pub fn accent(index: usize) -> Hsla {
    let color: Rgba = rgb(ACCENTS[index.min(ACCENTS.len() - 1)]);
    color.into()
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
    let light = is_light(choice, cx);
    cx.set_global(Theme::new(light, accent(accent_index)));
    cx.refresh_windows();
}

/// Applies the saved theme, or the default if the setup has not finished.
pub fn init(cx: &mut App) {
    let saved = prefs::load().unwrap_or_default();
    apply(cx, saved.theme, saved.accent);
}

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}
