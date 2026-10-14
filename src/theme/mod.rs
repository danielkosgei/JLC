//! The app's colors, stored as a gpui global and read via [`ActiveTheme`].
//!
//! The palette comes from the VLC Redesign Figma file (`187:328`, the main
//! player). That design is dark-only, so there is a single theme and no
//! switching with the system appearance.

use gpui::{App, Global, Hsla, rgb, rgba};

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
    pub volume_fill: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub fg_primary: Hsla,
    pub fg_secondary: Hsla,
    pub fg_tertiary: Hsla,
    pub divider: Hsla,
}

impl Global for Theme {}

impl Theme {
    pub fn vlc_dark() -> Self {
        Self {
            background: hex(0x1b1b1b),
            border: hex(0x373737),
            top_bar_background: hex(0x1b1b1b),
            controls_background: hex(0x1b1b1b),
            rail_background: hex(0x191919),
            sidebar_background: rgba(0x0e0e0ef2).into(),
            video_background: hex(0x000000),
            seek_track: hex(0x090909),
            seek_played: hex(0x371f06),
            // The design uses a green-to-yellow gradient here; a flat colour
            // until the gradient stops are read from Figma.
            volume_fill: hex(0x9bb84a),
            // Not in the design's variables. Picked to sit between the
            // sidebar and rail backgrounds.
            hover: hex(0x252525),
            accent: hex(0xd37918),
            accent_text: hex(0x161616),
            fg_primary: hex(0x969696),
            fg_secondary: hex(0x8f8f8f),
            fg_tertiary: hex(0x6b6b6b),
            divider: hex(0x222222),
        }
    }
}

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

pub fn init(cx: &mut App) {
    cx.set_global(Theme::vlc_dark());
}

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}
