//! The look of the app, from the `[colors]`, `[accents]`, `[sizes]`, `[shapes]`
//! and `[typography]` sections of settings.toml. Every value has a built-in
//! default, so a key left out of the file keeps its default.

use gpui::{Hsla, rgba};
use serde::{Deserialize, Serialize};

/// Reads "#rgb", "#rgba", "#rrggbb" or "#rrggbbaa". `None` for anything else.
pub fn parse_color(text: &str) -> Option<Hsla> {
    let digits = text.strip_prefix('#')?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    let short = |shift: u32| ((value >> shift) & 0xf) * 0x11;
    let rgba_value = match digits.len() {
        3 => (short(8) << 24) | (short(4) << 16) | (short(0) << 8) | 0xff,
        4 => (short(12) << 24) | (short(8) << 16) | (short(4) << 8) | short(0),
        6 => (value << 8) | 0xff,
        8 => value,
        _ => return None,
    };
    Some(rgba(rgba_value).into())
}

/// The colours of each mode. Unset colours take the built-in ones for the mode:
/// the dark table in dark mode and the light table in light mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Colors {
    pub dark: Palette,
    pub light: Palette,
}

impl Default for Colors {
    /// Nothing is set, so both modes use the built-in colours.
    fn default() -> Self {
        Self {
            dark: Palette::default(),
            light: Palette::default(),
        }
    }
}

/// Whether a section holds its built-in values. Such a section is left out of
/// the settings file, so it only appears there once a value is changed.
pub fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// The nine accent swatches offered in setup and in the settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Accents {
    pub swatches: Vec<String>,
}

impl Default for Accents {
    fn default() -> Self {
        Self {
            swatches: vec![
                "#fe8019".into(),
                "#fb4934".into(),
                "#fabd2f".into(),
                "#b8bb26".into(),
                "#8ec07c".into(),
                "#83a598".into(),
                "#d3869b".into(),
                "#b16286".into(),
                "#928374".into(),
            ],
        }
    }
}

/// One mode's colours. Each is "#rrggbb" or "#rrggbbaa". A colour that is
/// missing or not a colour takes the built-in value for the mode.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Palette {
    /// The window behind the video and the bars.
    pub background: Option<String>,
    /// Outlines and dashed drop zones.
    pub border: Option<String>,
    /// The title bar at the top of the player.
    pub top_bar_background: Option<String>,
    /// Dialog and button fills.
    pub controls_background: Option<String>,
    /// Separators in the sidebar and settings.
    pub rail_background: Option<String>,
    /// The sidebar and the customize dialog.
    pub sidebar_background: Option<String>,
    /// Behind the video frame.
    pub video_background: Option<String>,
    /// The unplayed part of the seek bar.
    pub seek_track: Option<String>,
    /// Hovered rows and buttons.
    pub hover: Option<String>,
    /// The unfilled part of the volume bar.
    pub volume_track: Option<String>,
    /// Text and glyphs drawn on the accent colour.
    pub accent_text: Option<String>,
    /// The brightest text.
    pub fg_bright: Option<String>,
    /// Headings.
    pub fg_heading: Option<String>,
    /// Main text.
    pub fg_primary: Option<String>,
    /// Secondary text and icons.
    pub fg_secondary: Option<String>,
    /// Tertiary text.
    pub fg_tertiary: Option<String>,
    /// Disabled text and icons.
    pub fg_disabled: Option<String>,
    /// Dividers between rows.
    pub divider: Option<String>,
    /// The settings and customize headers.
    pub settings_header: Option<String>,
    /// The settings search field.
    pub settings_search: Option<String>,
    /// The settings navigation column.
    pub settings_nav_panel: Option<String>,
    /// The selected settings item.
    pub settings_nav_selected: Option<String>,
    /// Text fields in settings.
    pub settings_field: Option<String>,
    /// Option rows and the drag preview.
    pub settings_option: Option<String>,
    /// The context menus.
    pub menu_background: Option<String>,
    /// Buttons in settings.
    pub settings_button: Option<String>,
    /// The knob of a switch that is off.
    pub toggle_off_knob: Option<String>,
    /// Pure white.
    pub white: Option<String>,
    /// Pure black.
    pub black: Option<String>,
    /// The played part of the seek bar. Unset, it follows the accent colour.
    pub seek_played: Option<String>,
}

impl Palette {
    /// The built-in dark colours.
    pub fn dark() -> Self {
        Self {
            background: Some("#1d2021".into()),
            border: Some("#504945".into()),
            top_bar_background: Some("#1d2021".into()),
            controls_background: Some("#282828".into()),
            rail_background: Some("#1d2021".into()),
            sidebar_background: Some("#1d2021f2".into()),
            video_background: Some("#000000".into()),
            seek_track: Some("#282828".into()),
            hover: Some("#3c3836".into()),
            volume_track: Some("#282828".into()),
            accent_text: Some("#1d2021".into()),
            fg_bright: Some("#fbf1c7".into()),
            fg_heading: Some("#ebdbb2".into()),
            fg_primary: Some("#bdae93".into()),
            fg_secondary: Some("#a89984".into()),
            fg_tertiary: Some("#7c6f64".into()),
            fg_disabled: Some("#504945".into()),
            divider: Some("#3c3836".into()),
            settings_header: Some("#1d2021".into()),
            settings_search: Some("#282828".into()),
            settings_nav_panel: Some("#282828f2".into()),
            settings_nav_selected: Some("#3c3836".into()),
            settings_field: Some("#1d2021".into()),
            settings_option: Some("#282828".into()),
            menu_background: Some("#1d2021".into()),
            settings_button: Some("#282828f2".into()),
            toggle_off_knob: Some("#665c54".into()),
            white: Some("#ffffff".into()),
            black: Some("#000000".into()),
            seek_played: None,
        }
    }

    /// The built-in light colours.
    pub fn light() -> Self {
        Self {
            background: Some("#f9f5d7".into()),
            border: Some("#bdae93".into()),
            top_bar_background: Some("#f9f5d7".into()),
            controls_background: Some("#ebdbb2".into()),
            rail_background: Some("#ebdbb2".into()),
            sidebar_background: Some("#d5c4a1f2".into()),
            video_background: Some("#000000".into()),
            seek_track: Some("#d5c4a1".into()),
            hover: Some("#d5c4a1".into()),
            volume_track: Some("#a89984".into()),
            accent_text: Some("#fbf1c7".into()),
            fg_bright: Some("#282828".into()),
            fg_heading: Some("#282828".into()),
            fg_primary: Some("#3c3836".into()),
            fg_secondary: Some("#504945".into()),
            fg_tertiary: Some("#7c6f64".into()),
            fg_disabled: Some("#a89984".into()),
            divider: Some("#bdae93".into()),
            settings_header: Some("#ebdbb2".into()),
            settings_search: Some("#f2e5bc".into()),
            settings_nav_panel: Some("#f2e5bcf2".into()),
            settings_nav_selected: Some("#d5c4a1".into()),
            settings_field: Some("#fbf1c7".into()),
            settings_option: Some("#ebdbb2".into()),
            menu_background: Some("#ebdbb2".into()),
            settings_button: Some("#ebdbb2f2".into()),
            toggle_off_knob: Some("#a89984".into()),
            white: Some("#ffffff".into()),
            black: Some("#000000".into()),
            seek_played: None,
        }
    }
}

/// Sizes of the player's bars, panels and windows, in pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sizes {
    /// The title bar at the top of the player. The customize dialog and side panels start below it.
    pub title_bar_height: f32,
    /// The bottom bar when it fits on one row.
    pub controls_height: f32,
    /// The seek row when the bottom bar is on two rows.
    pub seek_row_height: f32,
    /// The controls row when the bottom bar is on two rows.
    pub controls_row_height: f32,
    /// The width of the side panels that open over the video.
    pub panel_width: f32,
    /// The gap between a side panel and the window edge.
    pub panel_gap: f32,
    /// The icon rail of the sidebar.
    pub sidebar_rail_width: f32,
    /// The sidebar's panel, beside the rail.
    pub sidebar_panel_width: f32,
    /// The thumbnails in the sidebar lists.
    pub sidebar_thumb_size: f32,
    /// The header of the settings window.
    pub settings_header_height: f32,
    /// The settings window's navigation column.
    pub settings_nav_width: f32,
    /// Each item in the settings navigation.
    pub settings_item_width: f32,
    /// The minimize, maximize and close buttons.
    pub caption_button_width: f32,
}

impl Default for Sizes {
    fn default() -> Self {
        Self {
            title_bar_height: 32.0,
            controls_height: 54.0,
            seek_row_height: 44.0,
            controls_row_height: 56.0,
            panel_width: 400.0,
            panel_gap: 20.0,
            sidebar_rail_width: 50.0,
            sidebar_panel_width: 377.0,
            sidebar_thumb_size: 32.0,
            settings_header_height: 50.0,
            settings_nav_width: 200.0,
            settings_item_width: 188.0,
            caption_button_width: 36.0,
        }
    }
}

/// Corner radii of the player's surfaces, in pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shapes {
    /// The corners of the customize dialog and the side panels.
    pub panel_radius: f32,
    /// The corners of the customize dialog buttons.
    pub button_radius: f32,
}

impl Default for Shapes {
    fn default() -> Self {
        Self {
            panel_radius: 14.0,
            button_radius: 6.0,
        }
    }
}

/// Text settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Typography {
    /// The body text size in pixels. The other text sizes scale from it.
    pub font_size: f32,
}

impl Default for Typography {
    fn default() -> Self {
        Self { font_size: 14.0 }
    }
}

/// The font for all text. An empty family means the system's default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Font {
    pub family: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_colour_form() {
        assert!(parse_color("#1d2021").is_some());
        assert!(parse_color("#1d2021f2").is_some());
        assert!(parse_color("#abc").is_some());
        assert!(parse_color("#abcd").is_some());
        assert_eq!(parse_color("#000000"), parse_color("#000"));
    }

    #[test]
    fn rejects_what_is_not_a_colour() {
        assert!(parse_color("red").is_none());
        assert!(parse_color("1d2021").is_none());
        assert!(parse_color("#12345").is_none());
        assert!(parse_color("#zzzzzz").is_none());
    }

    #[test]
    fn a_partial_file_keeps_the_built_in_values() {
        let saved: crate::prefs::Prefs = toml::from_str(
            "[colors.dark]\nbackground = \"#000000\"\n\n[sizes]\ncontrols_height = 60.0\n",
        )
        .expect("a partial file parses");
        assert_eq!(saved.colors.dark.background.as_deref(), Some("#000000"));
        assert_eq!(saved.colors.dark.fg_primary, None);
        assert_eq!(saved.colors.light, Palette::default());
        // A key left out takes the built-in colour when the theme is built.
        let theme =
            crate::theme::Theme::new(false, parse_color("#fe8019").unwrap_or_default(), &saved);
        assert_eq!(theme.fg_primary, parse_color("#bdae93").unwrap_or_default());
        assert_eq!(theme.background, parse_color("#000000").unwrap_or_default());
        assert_eq!(saved.sizes.controls_height, 60.0);
        assert_eq!(
            saved.sizes.title_bar_height,
            Sizes::default().title_bar_height
        );
    }

    #[test]
    fn the_defaults_round_trip_through_the_file() {
        let text = toml::to_string_pretty(&crate::prefs::Prefs::default()).expect("serializes");
        let back: crate::prefs::Prefs = toml::from_str(&text).expect("parses");
        assert_eq!(back.colors, Colors::default());
        assert_eq!(back.sizes, Sizes::default());
        assert_eq!(back.accents.swatches.len(), 9);
    }
}
