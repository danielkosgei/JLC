//! Popup menus: sorting and view options, the item menus for files, folders
//! and playlists, and the right-click menu on the video.
//!
//! Built from exported PNGs. Icons with no matching file in `assets/icons/vlc`
//! use a text glyph instead, so their look is approximate.

use gpui::{prelude::*, *};

use super::{PlayerView, icon::icon};
use crate::theme::Theme;

/// Which menu is open.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Sort,
    View,
    File,
    Folder,
    Playlist,
    Video,
}

/// A menu that is open, and where it was opened.
#[derive(Clone, Copy)]
pub struct Opened {
    pub kind: Kind,
    pub position: Point<Pixels>,
}

/// What appears before a menu item's label.
#[derive(Clone, Copy)]
enum Mark {
    /// An icon from `assets/icons/vlc`.
    Svg(&'static str),
    /// A text glyph, for icons with no exported file.
    Glyph(&'static str),
}

#[derive(Clone, Copy)]
pub struct Item {
    label: &'static str,
    mark: Option<Mark>,
    /// Shown instead of a mark when the icon is muted (grey) in the design.
    muted: bool,
    shortcut: Option<&'static str>,
    submenu: bool,
    selected: bool,
}

impl Item {
    fn new(label: &'static str) -> Self {
        Self {
            label,
            mark: None,
            muted: false,
            shortcut: None,
            submenu: false,
            selected: false,
        }
    }

    fn svg(mut self, name: &'static str) -> Self {
        self.mark = Some(Mark::Svg(name));
        self
    }

    fn glyph(mut self, glyph: &'static str) -> Self {
        self.mark = Some(Mark::Glyph(glyph));
        self
    }

    fn muted(mut self) -> Self {
        self.muted = true;
        self
    }

    fn shortcut(mut self, keys: &'static str) -> Self {
        self.shortcut = Some(keys);
        self
    }

    fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }

    fn selected(mut self) -> Self {
        self.selected = true;
        self
    }
}

impl Kind {
    fn width(self) -> Pixels {
        match self {
            Kind::Video => px(284.),
            _ => px(257.),
        }
    }

    /// The menu's items, in groups. Groups are separated by a line.
    fn groups(self) -> Vec<Vec<Item>> {
        match self {
            Kind::Sort => vec![
                [
                    Item::new("Unwatched First").selected(),
                    Item::new("Watched First"),
                    Item::new("Newest First"),
                    Item::new("Oldest First"),
                    Item::new("Title A-Z"),
                    Item::new("Title Z-A"),
                    Item::new("Artist A-Z"),
                    Item::new("Artist Z-A"),
                    Item::new("Album A-Z"),
                    Item::new("Album Z-A"),
                    Item::new("Track Number Ascending"),
                    Item::new("Track Number Descending"),
                    Item::new("URI Ascending"),
                    Item::new("URI Descending"),
                    Item::new("Disc Number Ascending"),
                    Item::new("Disc Number Descending"),
                ]
                .to_vec(),
            ],
            Kind::View => vec![
                [
                    Item::new("Grid View").glyph("▦"),
                    Item::new("List View").svg("sidebar-view").selected(),
                ]
                .to_vec(),
            ],
            Kind::File => vec![
                [
                    Item::new("Play").svg("play"),
                    Item::new("Mark as Watched").glyph("✓"),
                    Item::new("Favorite").glyph("♡"),
                    Item::new("Stream").svg("rail-stream"),
                    Item::new("Convert").glyph("⇄"),
                    Item::new("Add to Queue").svg("ctl-queue"),
                    Item::new("Add to Playlist").svg("rail-playlist"),
                    Item::new("Show in File Explorer").svg("folder"),
                    Item::new("Go to Source").svg("arrow-right"),
                    Item::new("Add Subtitle Tracks").svg("settings-subtitles"),
                    Item::new("Add Audio Tracks").svg("ctl-audio"),
                    Item::new("Properties & Metadata")
                        .svg("settings-info")
                        .muted(),
                ]
                .to_vec(),
            ],
            Kind::Folder => vec![
                [
                    Item::new("Add File").svg("plus").muted(),
                    Item::new("Add Folder").svg("folder"),
                    Item::new("Edit Subtitle Tracks").svg("settings-subtitles"),
                    Item::new("Edit Audio Tracks").svg("ctl-audio"),
                    Item::new("Resync").glyph("↻"),
                    Item::new("Info").svg("settings-info").muted(),
                ]
                .to_vec(),
            ],
            Kind::Playlist => vec![
                [
                    Item::new("Play").svg("play"),
                    Item::new("Favorite").glyph("♡"),
                    Item::new("Shuffle").glyph("⇆"),
                    Item::new("Export Playlist").svg("folder"),
                    Item::new("Add to Queue").svg("ctl-queue"),
                    Item::new("Add Subtitle Tracks").svg("settings-subtitles"),
                    Item::new("Add Audio Tracks").svg("ctl-audio"),
                    Item::new("Properties & Metadata")
                        .svg("settings-info")
                        .muted(),
                ]
                .to_vec(),
            ],
            Kind::Video => vec![
                [
                    Item::new("Play").svg("play").shortcut("Space"),
                    Item::new("Stop").glyph("■").shortcut("S"),
                    Item::new("Previous Item").svg("prev").shortcut("P"),
                    Item::new("Next Item").svg("next").shortcut("N"),
                    Item::new("Record").svg("settings-recording").shortcut("R"),
                    Item::new("Hide UI")
                        .svg("win-fullscreen")
                        .shortcut("Ctrl + \\"),
                ]
                .to_vec(),
                [
                    Item::new("Playback").svg("settings-playback").submenu(),
                    Item::new("Video").svg("settings-video").submenu(),
                    Item::new("Audio").svg("ctl-audio").submenu(),
                    Item::new("Subtitle").svg("settings-subtitles").submenu(),
                    Item::new("More Settings").svg("ctl-settings").submenu(),
                ]
                .to_vec(),
                [
                    Item::new("Playlist").svg("rail-playlist").submenu(),
                    Item::new("Open Media").svg("folder").submenu(),
                ]
                .to_vec(),
                [Item::new("Quit VLC")
                    .svg("arrow-right")
                    .muted()
                    .shortcut("Ctrl + Q")]
                .to_vec(),
            ],
        }
    }
}

/// The menu for an item in the given list. Right-clicking the sidebar list
/// opens this.
pub fn kind_for_place(place: super::sidebar::Place) -> Kind {
    use super::sidebar::Place;
    match place {
        Place::Playlists => Kind::Playlist,
        Place::Season1 | Place::MySongs | Place::Home => Kind::File,
        _ => Kind::Folder,
    }
}

/// The open menu, drawn above the window. A click anywhere closes it.
pub fn overlay(theme: &Theme, opened: Opened, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .on_mouse_down(MouseButton::Left, cx.listener(close))
        .on_mouse_down(MouseButton::Right, cx.listener(close))
        .child(
            div()
                .absolute()
                .left(opened.position.x)
                .top(opened.position.y)
                .child(panel(theme, opened.kind, cx)),
        )
}

fn close(this: &mut PlayerView, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<PlayerView>) {
    this.menu = None;
    cx.notify();
}

fn panel(theme: &Theme, kind: Kind, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut panel = div()
        .flex()
        .flex_col()
        .w(kind.width())
        .p(px(4.))
        .rounded(px(6.))
        .bg(theme.settings_option);

    for (index, group) in kind.groups().into_iter().enumerate() {
        if index > 0 {
            panel = panel.child(div().h(px(1.)).w_full().my(px(4.)).bg(theme.divider));
        }
        for item in group {
            panel = panel.child(row(theme, item, cx));
        }
    }
    panel
}

fn row(theme: &Theme, item: Item, cx: &Context<PlayerView>) -> impl IntoElement {
    let hover = theme.settings_nav_selected;
    let mark_color = if item.muted {
        theme.fg_secondary
    } else {
        theme.accent
    };

    let mut row = div()
        .id(item.label)
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .h(px(48.))
        .px(px(14.))
        .rounded(px(4.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(cx.listener(close_on_click));

    if item.selected {
        row = row.bg(hover);
    }

    if let Some(mark) = item.mark {
        row = row.child(match mark {
            Mark::Svg(name) => icon(name, px(24.), mark_color).into_any_element(),
            Mark::Glyph(glyph) => div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.))
                .text_size(px(16.))
                .text_color(mark_color)
                .child(glyph)
                .into_any_element(),
        });
    }

    row = row.child(
        div()
            .flex_1()
            .text_sm()
            .text_color(theme.fg_secondary)
            .child(item.label),
    );

    if let Some(keys) = item.shortcut {
        row = row.child(div().text_sm().text_color(theme.fg_tertiary).child(keys));
    }
    if item.submenu {
        row = row.child(icon("settings-chevron-right", px(24.), theme.fg_secondary));
    }
    if item.selected {
        row = row.child(div().text_size(px(16.)).text_color(theme.accent).child("✓"));
    }
    row
}

fn close_on_click(
    this: &mut PlayerView,
    _: &ClickEvent,
    _: &mut Window,
    cx: &mut Context<PlayerView>,
) {
    this.menu = None;
    cx.notify();
}
