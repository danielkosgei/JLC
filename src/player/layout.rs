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
    FileName,
    FolderName,
    /// The "..." menu, the sidebar toggle, the folder, the title and the
    /// fullscreen button start in the top bar, and can be moved to the bottom one.
    Menu,
    SidebarToggle,
    Location,
    Title,
    Fullscreen,
}

impl Control {
    /// Spacers and dividers can appear more than once. Other controls appear once.
    pub fn repeatable(self) -> bool {
        matches!(self, Control::Spacer | Control::Divider)
    }
}

/// A control being dragged: from the palette, or from a place on the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dragged {
    pub control: Control,
    /// The strip (`true` for the right one) and position it came from, or
    /// `None` when it comes from the palette.
    pub from: Option<(bool, usize)>,
}

/// The two strips of the bottom bar: `left` sits before the transport buttons,
/// `right` after them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub left: Vec<Control>,
    pub right: Vec<Control>,
}

impl Layout {
    /// Whether a control is on the bottom bar.
    pub fn contains(&self, control: Control) -> bool {
        self.left.contains(&control) || self.right.contains(&control)
    }

    /// Whether the user has put anything on the bar. A bar with something on it
    /// is drawn on two rows, with the seek bar above the controls.
    pub fn customized(&self) -> bool {
        !self.left.is_empty() || !self.right.is_empty()
    }

    fn strip_mut(&mut self, right: bool) -> &mut Vec<Control> {
        if right {
            &mut self.right
        } else {
            &mut self.left
        }
    }

    /// Takes a control off the bar, from the place it was dragged from.
    pub fn take(&mut self, dragged: &Dragged) {
        if let Some((right, index)) = dragged.from {
            let strip = self.strip_mut(right);
            if index < strip.len() {
                strip.remove(index);
            }
        }
    }

    /// Drops a dragged control on a strip, in front of the control at `before`,
    /// or at the end. A control that can appear only once is moved there from
    /// wherever it was.
    pub fn drop_on(&mut self, dragged: &Dragged, right: bool, before: Option<usize>) {
        let mut before = before;
        let mut origin = dragged.from;
        if origin.is_none() && !dragged.control.repeatable() {
            origin = [false, true].into_iter().find_map(|strip| {
                let items = if strip { &self.right } else { &self.left };
                items
                    .iter()
                    .position(|item| *item == dragged.control)
                    .map(|index| (strip, index))
            });
        }
        if let Some((from_right, index)) = origin {
            self.take(&Dragged {
                control: dragged.control,
                from: Some((from_right, index)),
            });
            if from_right == right
                && let Some(target) = before
                && index < target
            {
                before = Some(target - 1);
            }
        }
        let strip = self.strip_mut(right);
        match before {
            Some(position) if position <= strip.len() => strip.insert(position, dragged.control),
            _ => strip.push(dragged.control),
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
        label: concat!("Quit ", env!("APP_NAME")),
        icon: "quit",
        control: Some(Control::Quit),
    },
    Entry {
        label: concat!(env!("APP_NAME"), " Settings"),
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
        control: Some(Control::FileName),
    },
    Entry {
        label: "Artist Name",
        icon: "artist-design",
        control: None,
    },
    Entry {
        label: "Folder Name",
        icon: "info",
        control: Some(Control::FolderName),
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
    match control {
        Control::Menu => return "Menu",
        Control::SidebarToggle => return "Sidebar",
        Control::Location => return "Folder",
        Control::Title => return "Title",
        Control::Fullscreen => return "Fullscreen",
        _ => {}
    }
    PALETTE
        .iter()
        .find(|entry| entry.control == Some(control))
        .map(|entry| entry.label)
        .unwrap_or("")
}

/// The icon for a control, from the palette.
pub fn icon_of(control: Control) -> &'static str {
    match control {
        Control::Menu => return "more",
        Control::SidebarToggle => return "sidebar-toggle",
        Control::Location => return "videos",
        Control::Fullscreen => return "win-fullscreen",
        _ => {}
    }
    PALETTE
        .iter()
        .find(|entry| entry.control == Some(control))
        .map(|entry| entry.icon)
        .unwrap_or("info")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(control: Control) -> Dragged {
        Dragged {
            control,
            from: None,
        }
    }

    #[test]
    fn once_only_controls_move_between_strips() {
        let mut layout = Layout::default();
        layout.drop_on(&palette(Control::Stop), false, None);
        layout.drop_on(&palette(Control::Stop), true, None);
        assert!(layout.left.is_empty());
        assert_eq!(layout.right, vec![Control::Stop]);
    }

    #[test]
    fn spacers_and_dividers_repeat() {
        let mut layout = Layout::default();
        layout.drop_on(&palette(Control::Spacer), false, None);
        layout.drop_on(&palette(Control::Spacer), false, None);
        assert_eq!(layout.left, vec![Control::Spacer, Control::Spacer]);
    }

    #[test]
    fn dropping_in_front_of_a_control_reorders() {
        let mut layout = Layout {
            left: vec![Control::Stop, Control::Snapshot, Control::Home],
            right: vec![],
        };
        let dragged = Dragged {
            control: Control::Home,
            from: Some((false, 2)),
        };
        layout.drop_on(&dragged, false, Some(0));
        assert_eq!(
            layout.left,
            vec![Control::Home, Control::Stop, Control::Snapshot]
        );
        let dragged = Dragged {
            control: Control::Home,
            from: Some((false, 0)),
        };
        layout.drop_on(&dragged, false, Some(3));
        assert_eq!(
            layout.left,
            vec![Control::Stop, Control::Snapshot, Control::Home]
        );
    }

    #[test]
    fn take_removes_the_dragged_copy() {
        let mut layout = Layout {
            left: vec![Control::Divider, Control::Divider],
            right: vec![],
        };
        layout.take(&Dragged {
            control: Control::Divider,
            from: Some((false, 1)),
        });
        assert_eq!(layout.left, vec![Control::Divider]);
    }

    #[test]
    fn layout_round_trips_through_toml() {
        let mut layout = Layout::default();
        layout.drop_on(&palette(Control::Backward15), false, None);
        layout.drop_on(&palette(Control::Snapshot), true, None);
        let text = toml::to_string(&layout).unwrap();
        let back: Layout = toml::from_str(&text).unwrap();
        assert_eq!(back, layout);
    }
}
