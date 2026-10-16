//! The controls the user places in the player's bottom bar, from the Customize
//! Player design. Each control either runs a real action, or is shown greyed out
//! in the palette because its feature is not built yet.

use gpui::{App, Global};
use serde::{Deserialize, Serialize};

/// A control that can sit in the bottom bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    Spacer,
    Divider,
    Backward10,
    Forward10,
    Backward15,
    Forward15,
    Stop,
    Snapshot,
    Sidebar,
    Home,
    Playlists,
    Settings,
    Quit,
}

impl Control {
    /// Spacers and dividers can appear more than once. Other controls appear once.
    pub fn repeatable(self) -> bool {
        matches!(self, Control::Spacer | Control::Divider)
    }
}

/// The two strips of the bottom bar: `left` sits before the transport buttons,
/// `right` after the volume.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub left: Vec<Control>,
    pub right: Vec<Control>,
}

impl Layout {
    /// Puts `control` at the end of `strip`. A control that can appear only
    /// once is moved there from wherever it was.
    pub fn place(&mut self, control: Control, right: bool) {
        if !control.repeatable() {
            self.remove(control);
        }
        if right {
            self.right.push(control);
        } else {
            self.left.push(control);
        }
    }

    /// Takes `control` off the bar. Removes one copy if it appears more than once.
    pub fn remove(&mut self, control: Control) {
        for strip in [&mut self.left, &mut self.right] {
            if let Some(index) = strip.iter().position(|item| *item == control) {
                strip.remove(index);
                return;
            }
        }
    }
}

/// The layout the bar is drawn with, kept in memory and saved with the settings.
pub struct CurrentLayout(pub Layout);

impl Global for CurrentLayout {}

/// The layout the bar is drawn with.
pub fn current(cx: &App) -> Layout {
    cx.try_global::<CurrentLayout>()
        .map(|current| current.0.clone())
        .unwrap_or_default()
}

/// Loads the saved layout when the app starts.
pub fn init(cx: &mut App) {
    let saved = crate::prefs::load()
        .map(|prefs| prefs.player_layout)
        .unwrap_or_default();
    cx.set_global(CurrentLayout(saved));
}

/// Saves a layout, and redraws the windows with it.
pub fn save(cx: &mut App, layout: Layout) {
    crate::prefs::set_player_layout(layout.clone());
    cx.set_global(CurrentLayout(layout));
    cx.refresh_windows();
}

/// One entry in the palette: its label, its icon, and the control it places,
/// or `None` for a feature that is not built yet.
pub struct Entry {
    pub label: &'static str,
    pub icon: &'static str,
    pub control: Option<Control>,
}

/// The palette, in the order of the design.
pub const PALETTE: &[Entry] = &[
    Entry {
        label: "Spacer",
        icon: "",
        control: Some(Control::Spacer),
    },
    Entry {
        label: "Divider",
        icon: "divider",
        control: Some(Control::Divider),
    },
    Entry {
        label: "Playback Speed",
        icon: "speed",
        control: None,
    },
    Entry {
        label: "Forward 10s",
        icon: "forward-10",
        control: Some(Control::Forward10),
    },
    Entry {
        label: "Backward 10s",
        icon: "backward-10",
        control: Some(Control::Backward10),
    },
    Entry {
        label: "Forward 15s",
        icon: "forward-15",
        control: Some(Control::Forward15),
    },
    Entry {
        label: "Backward 15s",
        icon: "backward-15",
        control: Some(Control::Backward15),
    },
    Entry {
        label: "Stop",
        icon: "stop",
        control: Some(Control::Stop),
    },
    Entry {
        label: "Repeat",
        icon: "repeat",
        control: None,
    },
    Entry {
        label: "Shuffle",
        icon: "shuffle",
        control: None,
    },
    Entry {
        label: "Record",
        icon: "record",
        control: None,
    },
    Entry {
        label: "Snapshot",
        icon: "snapshot-camera",
        control: Some(Control::Snapshot),
    },
    Entry {
        label: "Picture in Picture",
        icon: "pip",
        control: None,
    },
    Entry {
        label: "HDR",
        icon: "hdr",
        control: None,
    },
    Entry {
        label: "Zoom",
        icon: "zoom",
        control: None,
    },
    Entry {
        label: "Right Sidebar",
        icon: "expand-sidebar",
        control: Some(Control::Sidebar),
    },
    Entry {
        label: "Quit VLC",
        icon: "quit",
        control: Some(Control::Quit),
    },
    Entry {
        label: "VLC Settings",
        icon: "preferences",
        control: Some(Control::Settings),
    },
    Entry {
        label: "Go Home",
        icon: "home",
        control: Some(Control::Home),
    },
    Entry {
        label: "Thumbnail",
        icon: "thumbnail",
        control: None,
    },
    Entry {
        label: "File Name",
        icon: "info",
        control: None,
    },
    Entry {
        label: "Artist Name",
        icon: "artist-design",
        control: None,
    },
    Entry {
        label: "Folder Name",
        icon: "info",
        control: None,
    },
    Entry {
        label: "Playlist Name",
        icon: "info",
        control: None,
    },
    Entry {
        label: "Properties",
        icon: "info",
        control: None,
    },
    Entry {
        label: "Replay",
        icon: "replay",
        control: None,
    },
    Entry {
        label: "Chapters",
        icon: "chapters",
        control: None,
    },
    Entry {
        label: "Favorite",
        icon: "favorite",
        control: None,
    },
    Entry {
        label: "Bookmark",
        icon: "bookmark",
        control: None,
    },
    Entry {
        label: "Bookmarks",
        icon: "bookmarks",
        control: None,
    },
    Entry {
        label: "Playlists",
        icon: "playlist",
        control: Some(Control::Playlists),
    },
];

/// A control's label, from the palette.
pub fn label_of(control: Control) -> &'static str {
    PALETTE
        .iter()
        .find(|entry| entry.control == Some(control))
        .map(|entry| entry.label)
        .unwrap_or("")
}

/// The icon for a control, from the palette.
pub fn icon_of(control: Control) -> &'static str {
    PALETTE
        .iter()
        .find(|entry| entry.control == Some(control))
        .map(|entry| entry.icon)
        .unwrap_or("info")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_only_controls_move_between_strips() {
        let mut layout = Layout::default();
        layout.place(Control::Stop, false);
        layout.place(Control::Stop, true);
        assert!(layout.left.is_empty());
        assert_eq!(layout.right, vec![Control::Stop]);
    }

    #[test]
    fn spacers_and_dividers_repeat() {
        let mut layout = Layout::default();
        layout.place(Control::Spacer, false);
        layout.place(Control::Spacer, false);
        assert_eq!(layout.left, vec![Control::Spacer, Control::Spacer]);
    }

    #[test]
    fn remove_takes_one_copy() {
        let mut layout = Layout::default();
        layout.place(Control::Divider, true);
        layout.place(Control::Divider, true);
        layout.remove(Control::Divider);
        assert_eq!(layout.right, vec![Control::Divider]);
    }

    #[test]
    fn layout_round_trips_through_toml() {
        let mut layout = Layout::default();
        layout.place(Control::Backward15, false);
        layout.place(Control::Snapshot, true);
        let text = toml::to_string(&layout).unwrap();
        let back: Layout = toml::from_str(&text).unwrap();
        assert_eq!(back, layout);
    }
}
