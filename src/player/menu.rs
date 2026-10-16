//! Popup menus: sorting and view options, the item menus for files, folders
//! and playlists, the right-click menu on the video, and the main menu from
//! the top bar, with its profile list.
//!
//! Built from exported PNGs. Icons with no matching file in `assets/icons/vlc`
//! use a text glyph instead, so their look is approximate.

use gpui::{prelude::*, *};

use super::{
    PlayerView,
    icon::{self, icon},
};
use crate::dialog::{self, Dialog};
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
    App,
    Profiles,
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
    /// A two-tone icon from `assets/icons/duo`, drawn in the accent colours.
    Duo(&'static str),
}

/// What pressing an item does, beyond closing the menu.
#[derive(Clone, Copy, PartialEq)]
enum Action {
    None,
    /// Opens the profile list beside the menu.
    Profiles,
    /// Hides the top bar, sidebar and controls.
    HideUi,
    /// Shows the browser as cards.
    Grid,
    /// Shows the browser as rows.
    List,
    /// Opens a dialog window.
    Dialog(Dialog),
    /// Opens the customize overlay.
    Customize,
    /// Sorts the media folder's videos.
    Sort(crate::media::Order),
    /// Plays or pauses the current file.
    TogglePlay,
    /// Adds the current file to the queue.
    AddToQueue,
    Stop,
    Previous,
    Next,
    /// Asks for files to play.
    OpenFiles,
    /// Asks for a folder to use as the media folder.
    OpenFolder,
    Settings,
    Quit,
}

#[derive(Clone, Copy)]
pub struct Item {
    label: &'static str,
    mark: Option<Mark>,
    shortcut: Option<&'static str>,
    submenu: bool,
    selected: bool,
    action: Action,
}

impl Item {
    fn new(label: &'static str) -> Self {
        Self {
            label,
            mark: None,
            shortcut: None,
            submenu: false,
            selected: false,
            action: Action::None,
        }
    }

    fn svg(mut self, name: &'static str) -> Self {
        self.mark = Some(Mark::Svg(name));
        self
    }

    fn duo(mut self, name: &'static str) -> Self {
        self.mark = Some(Mark::Duo(name));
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

    fn acts(mut self, action: Action) -> Self {
        self.action = action;
        self
    }

    fn opens(mut self, dialog: Dialog) -> Self {
        self.action = Action::Dialog(dialog);
        self
    }

    fn hides_ui(mut self) -> Self {
        self.action = Action::HideUi;
        self
    }

    fn opens_profiles(mut self) -> Self {
        self.action = Action::Profiles;
        self.submenu = true;
        self
    }
}

/// Each row is 48px tall, and dividers add 9px.
const ROW: f32 = 48.;
const DIVIDER: f32 = 9.;
const PADDING: f32 = 4.;

impl Kind {
    fn width(self) -> Pixels {
        match self {
            Kind::Video => px(284.),
            Kind::App => px(405.),
            Kind::Profiles => px(295.),
            _ => px(257.),
        }
    }

    /// The menu's items, in groups. Groups are separated by a line.
    fn groups(self, list_mode: bool, order: crate::media::Order) -> Vec<Vec<Item>> {
        match self {
            Kind::Sort => {
                // Each order is a row that sets it. The current one is marked.
                let row = |label: &'static str, value: crate::media::Order| {
                    let item = Item::new(label).acts(Action::Sort(value));
                    if order == value {
                        item.selected()
                    } else {
                        item
                    }
                };
                vec![vec![
                    row("Unwatched First", crate::media::Order::UnwatchedFirst),
                    row("Watched First", crate::media::Order::WatchedFirst),
                    row("Newest First", crate::media::Order::NewestFirst),
                    row("Oldest First", crate::media::Order::OldestFirst),
                    row("Title A-Z", crate::media::Order::TitleAscending),
                    row("Title Z-A", crate::media::Order::TitleDescending),
                ]]
            }
            Kind::View => {
                let grid = Item::new("Grid View").svg("grid").acts(Action::Grid);
                let list = Item::new("List View")
                    .svg("sidebar-view")
                    .acts(Action::List);
                let (grid, list) = if list_mode {
                    (grid, list.selected())
                } else {
                    (grid.selected(), list)
                };
                vec![vec![grid, list]]
            }
            Kind::File => vec![
                [
                    Item::new("Play").duo("play"),
                    Item::new("Mark as Watched").duo("check"),
                    Item::new("Favorite").duo("favorite"),
                    Item::new("Stream").duo("streaming"),
                    Item::new("Convert").duo("swap"),
                    Item::new("Add to Queue")
                        .duo("queue")
                        .acts(Action::AddToQueue),
                    Item::new("Add to Playlist").duo("playlist"),
                    Item::new("Show in File Explorer").duo("folder"),
                    Item::new("Go to Source").duo("go-source"),
                    Item::new("Add Subtitle Tracks")
                        .duo("subtitles")
                        .opens(Dialog::AddSubtitles),
                    Item::new("Add Audio Tracks").duo("audio"),
                    Item::new("Properties & Metadata").duo("info"),
                ]
                .to_vec(),
            ],
            Kind::Folder => vec![
                [
                    Item::new("Add File").duo("add"),
                    Item::new("Add Folder").duo("new-folder"),
                    Item::new("Edit Subtitle Tracks").duo("subtitles"),
                    Item::new("Edit Audio Tracks").duo("audio"),
                    Item::new("Resync").duo("resync"),
                    Item::new("Info").duo("info"),
                ]
                .to_vec(),
            ],
            Kind::Playlist => vec![
                [
                    Item::new("Play").duo("play"),
                    Item::new("Favorite").duo("favorite"),
                    Item::new("Shuffle").duo("shuffle"),
                    Item::new("Export Playlist").duo("export"),
                    Item::new("Add to Queue")
                        .duo("queue")
                        .acts(Action::AddToQueue),
                    Item::new("Add Subtitle Tracks")
                        .duo("subtitles")
                        .opens(Dialog::AddSubtitles),
                    Item::new("Add Audio Tracks").duo("audio"),
                    Item::new("Properties & Metadata").duo("info"),
                ]
                .to_vec(),
            ],
            Kind::Video => vec![
                [
                    Item::new("Play")
                        .duo("play")
                        .shortcut("Space")
                        .acts(Action::TogglePlay),
                    Item::new("Stop")
                        .duo("stop")
                        .shortcut("S")
                        .acts(Action::Stop),
                    Item::new("Previous Item")
                        .duo("prev")
                        .shortcut("P")
                        .acts(Action::Previous),
                    Item::new("Next Item")
                        .duo("next")
                        .shortcut("N")
                        .acts(Action::Next),
                    Item::new("Record").duo("record").shortcut("R"),
                    Item::new("Hide UI")
                        .duo("hide-ui")
                        .shortcut("Ctrl + \\")
                        .hides_ui(),
                ]
                .to_vec(),
                [
                    Item::new("Playback").duo("playback").submenu(),
                    Item::new("Video").duo("video").submenu(),
                    Item::new("Audio").duo("audio").submenu(),
                    Item::new("Subtitle").duo("subtitles").submenu(),
                    Item::new("More Settings").duo("settings").submenu(),
                ]
                .to_vec(),
                [
                    Item::new("Playlist").duo("playlist").submenu(),
                    Item::new("Open Media").duo("open-media").submenu(),
                ]
                .to_vec(),
                [Item::new(concat!("Quit ", env!("APP_NAME")))
                    .duo("quit")
                    .shortcut("Ctrl + Q")
                    .acts(Action::Quit)]
                .to_vec(),
            ],
            Kind::App => vec![
                [
                    Item::new("Open File(s)")
                        .duo("open-media")
                        .shortcut("Ctrl + O")
                        .acts(Action::OpenFiles),
                    Item::new("Open Folder")
                        .duo("folder")
                        .shortcut("Ctrl + F")
                        .acts(Action::OpenFolder),
                    Item::new("Open Network Stream")
                        .duo("streaming")
                        .shortcut("Ctrl + N")
                        .opens(Dialog::Network),
                    Item::new("Open Disc").duo("disc").shortcut("Ctrl + D"),
                    Item::new("Open Capture Device")
                        .duo("capture-device")
                        .shortcut("Ctrl + C"),
                    Item::new("Convert").duo("swap").shortcut("Ctrl + R"),
                ]
                .to_vec(),
                [
                    Item::new("Open Recent").duo("recent").submenu(),
                    Item::new("Profile (Movies)")
                        .duo("profile")
                        .submenu()
                        .opens_profiles(),
                ]
                .to_vec(),
                [
                    Item::new("Keyboard Shortcuts")
                        .duo("hotkeys")
                        .opens(Dialog::Keyboard),
                    Item::new("Customize Player")
                        .duo("paint")
                        .acts(Action::Customize),
                    Item::new("Settings")
                        .duo("settings")
                        .shortcut("Ctrl + P")
                        .acts(Action::Settings),
                ]
                .to_vec(),
                [Item::new(concat!("About ", env!("APP_NAME")))
                    .duo("info")
                    .shortcut("Shift + F1")]
                .to_vec(),
            ],
            Kind::Profiles => vec![
                [
                    Item::new("Movies").selected(),
                    Item::new("Shows"),
                    Item::new("Music"),
                    Item::new("Work"),
                ]
                .to_vec(),
                [Item::new("New").svg("plus")].to_vec(),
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
        Place::Season1 | Place::Home => Kind::File,
        _ => Kind::Folder,
    }
}

/// The open menu, drawn above the window. A click anywhere closes it.
pub fn overlay(
    theme: &Theme,
    opened: Opened,
    list_mode: bool,
    order: crate::media::Order,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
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
                .child(panel(theme, opened, list_mode, order, cx)),
        )
}

fn close(this: &mut PlayerView, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<PlayerView>) {
    this.menu = None;
    cx.notify();
}

fn panel(
    theme: &Theme,
    opened: Opened,
    list_mode: bool,
    order: crate::media::Order,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let kind = opened.kind;
    let mut panel = div()
        .flex()
        .flex_col()
        .w(kind.width())
        .p(px(PADDING))
        .rounded(px(6.))
        .bg(theme.settings_option);

    // Each row's top edge, from the menu's top, so submenus can open beside it.
    let mut top = PADDING;
    for (index, group) in kind.groups(list_mode, order).into_iter().enumerate() {
        if index > 0 {
            panel = panel.child(div().h(px(1.)).w_full().my(px(4.)).bg(theme.divider));
            top += DIVIDER;
        }
        for item in group {
            let row_at = point(opened.position.x, opened.position.y + px(top));
            panel = panel.child(row(theme, item, kind.width(), row_at, cx));
            top += ROW;
        }
    }
    panel
}

fn row(
    theme: &Theme,
    item: Item,
    menu_width: Pixels,
    row_at: Point<Pixels>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let hover = theme.settings_nav_selected;
    let mark_color = theme.accent;

    let mut row = div()
        .id(item.label)
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .h(px(ROW))
        .px(px(14.))
        .rounded(px(4.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover));

    row = match item.action {
        Action::None => row.on_click(cx.listener(close_on_click)),
        Action::Dialog(dialog) => row.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.menu = None;
            dialog::open(cx, dialog);
            cx.notify();
        })),
        Action::Customize => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.customizing = Some(super::layout::current(cx));
            this.menu = None;
            cx.notify();
        })),
        Action::Grid => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.list_mode = false;
            this.menu = None;
            cx.notify();
        })),
        Action::List => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.list_mode = true;
            this.menu = None;
            cx.notify();
        })),
        Action::HideUi => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.hide_ui = true;
            this.menu = None;
            cx.notify();
        })),
        Action::Sort(order) => row.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.order = order;
            this.menu = None;
            cx.notify();
        })),
        Action::TogglePlay => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            crate::engine::toggle_play(cx);
            this.menu = None;
            cx.notify();
        })),
        Action::Stop => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            crate::engine::stop(cx);
            this.menu = None;
            cx.notify();
        })),
        Action::Previous => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            crate::engine::step(cx, -1);
            this.menu = None;
            cx.notify();
        })),
        Action::Next => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            crate::engine::step(cx, 1);
            this.menu = None;
            cx.notify();
        })),
        Action::OpenFiles => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.menu = None;
            this.open_files(cx);
            cx.notify();
        })),
        Action::OpenFolder => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.menu = None;
            this.open_folder_picker(cx);
            cx.notify();
        })),
        Action::Settings => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.menu = None;
            crate::settings::open_window(cx);
            cx.notify();
        })),
        Action::AddToQueue => row.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            crate::engine::add_to_queue(cx);
            this.menu = None;
            cx.notify();
        })),
        Action::Quit => row.on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.quit())),
        Action::Profiles => row.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            // The profile list opens just to the right of the menu.
            this.menu = Some(Opened {
                kind: Kind::Profiles,
                position: point(row_at.x + menu_width + px(4.), row_at.y),
            });
            cx.notify();
        })),
    };

    if item.selected {
        row = row.bg(hover);
    }

    if let Some(mark) = item.mark {
        row = row.child(match mark {
            Mark::Svg(name) => icon(name, px(24.), mark_color).into_any_element(),
            Mark::Duo(name) => icon::duo(theme, name),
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
        row = row.child(icon("check", px(20.), theme.accent));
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
