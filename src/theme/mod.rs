//! The app's colors, stored as a gpui global and read via [`ActiveTheme`].
//!
//! The palettes come from the VLC Redesign Figma file (the player at `187:328`
//! and the settings at `999:5047`). The dark palette is the design's. The light
//! palette is a light counterpart, chosen in the first-run setup. The accent
//! colour can be any of the design's swatches.

use gpui::{App, Global, Hsla, Rgba, WindowAppearance, rgb, rgba};

use crate::prefs;

/// The nine accent swatches from the design.
const ACCENTS: [u32; 9] = [
    0xd37918, 0xe15032, 0xc49e23, 0x19a234, 0x18aad3, 0x185dd3, 0x8e42ff, 0xf052b3, 0xafafaf,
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
                background: hex(0xefefef),
                border: hex(0x9b9b9b),
                top_bar_background: hex(0xababaa),
                controls_background: hex(0xababaa),
                rail_background: hex(0xababaa),
                sidebar_background: rgba(0xc1c1c0f2).into(),
                video_background: hex(0x000000),
                seek_track: hex(0xdedede),
                // A pale tint of the accent for the played part of the bar.
                seek_played: Hsla {
                    s: accent.s * 0.55,
                    l: 0.72,
                    ..accent
                },
                hover: hex(0xd6d6d6),
                accent,
                light: true,
                volume_track: hex(0x888888),
                accent_dim,
                accent_text: hex(0xffffff),
                accent_swatches: swatches(),
                fg_bright: hex(0x111111),
                fg_heading: hex(0x222222),
                fg_primary: hex(0x333333),
                fg_secondary: hex(0x2e2e2e),
                fg_tertiary: hex(0x6b6b6b),
                fg_disabled: hex(0xaaaaaa),
                divider: hex(0xacacac),
                settings_header: hex(0xdedede),
                settings_search: hex(0xe0e0e0),
                settings_nav_panel: rgba(0xe4e4e4f2).into(),
                settings_nav_selected: hex(0xd0d0d0),
                settings_field: hex(0xffffff),
                settings_option: hex(0xd5d5d5),
                settings_button: rgba(0xd5d5d5f2).into(),
                toggle_off_knob: hex(0x888888),
                white: hex(0xffffff),
                black: hex(0x000000),
            }
        } else {
            Self {
                background: hex(0x1b1b1b),
                border: hex(0x373737),
                top_bar_background: hex(0x1b1b1b),
                controls_background: hex(0x1b1b1b),
                rail_background: hex(0x191919),
                sidebar_background: rgba(0x0e0e0ef2).into(),
                video_background: hex(0x000000),
                seek_track: hex(0x090909),
                // A deep tint of the accent for the played part of the bar.
                seek_played: Hsla { l: 0.12, ..accent },
                // The design uses a green-to-yellow gradient here; a flat colour
                // until the gradient stops are read from Figma.
                // Not in the design's variables. Picked to sit between the
                // sidebar and rail backgrounds.
                hover: hex(0x252525),
                accent,
                light: false,
                volume_track: hex(0x090909),
                accent_dim,
                accent_text: hex(0x161616),
                accent_swatches: swatches(),
                fg_bright: hex(0xeaeaea),
                fg_heading: hex(0xc6c6c6),
                fg_primary: hex(0x969696),
                fg_secondary: hex(0x8f8f8f),
                fg_tertiary: hex(0x6b6b6b),
                fg_disabled: hex(0x404040),
                divider: hex(0x222222),
                settings_header: hex(0x090909),
                settings_search: hex(0x151515),
                settings_nav_panel: rgba(0x191919f2).into(),
                settings_nav_selected: hex(0x222222),
                settings_field: hex(0x090909),
                settings_option: hex(0x191919),
                settings_button: rgba(0x191919f2).into(),
                toggle_off_knob: hex(0x404040),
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
