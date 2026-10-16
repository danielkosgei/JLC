use gpui::{prelude::*, *};

use super::{
    PlayerView,
    icon::icon,
    menu::{self, Kind, Opened},
};
use crate::dialog::{self, Dialog};
use std::path::PathBuf;

use crate::{engine, media, playlists, streams, theme::Theme};

const RAIL_WIDTH: Pixels = px(50.);
const PANEL_WIDTH: Pixels = px(377.);
const THUMB_SIZE: Pixels = px(32.);

/// A screen in the sidebar. The panel shows a path of these, starting at a
/// root from the icon rail and going one level deeper for each folder opened.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Home,
    Videos,
    Shows,
    TheWand,
    Season1,
    Music,
    Network,
    Playlists,
}

impl Place {
    fn label(self) -> &'static str {
        match self {
            Place::Home => "Home",
            Place::Videos => "Videos",
            Place::Shows => "Shows",
            Place::TheWand => "The Wand",
            Place::Season1 => "S01",
            Place::Music => "Music",
            Place::Network => "Network",
            Place::Playlists => "Playlists",
        }
    }

    fn count(self) -> &'static str {
        match self {
            Place::Home => "110 items",
            Place::Videos | Place::Shows | Place::TheWand => "3 items",
            Place::Season1 => "15 items",
            Place::Music => "4 items",
            Place::Network | Place::Playlists => "2 items",
        }
    }
}

/// Icon rail on the left, plus the panel for the current place.
/// `path` is never empty: its first entry is a root from the rail.
pub fn sidebar(
    theme: &Theme,
    path: &[Place],
    can_go_back: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .h_full()
        .child(rail(theme, path, cx))
        .child(panel(theme, path, can_go_back, cx))
}

/// The orange, filled variant of a rail icon, shown for the place that is open.
fn active_name(name: &'static str) -> &'static str {
    match name {
        "rail-home" => "active-home",
        "rail-media" => "active-videos",
        "rail-music" => "active-music",
        "rail-stream" => "active-network",
        "rail-playlist" => "active-playlist",
        other => other,
    }
}

/// The labelled navigation of the browser: the places of the icon rail with
/// their names, in a panel beside the content.
pub fn nav(theme: &Theme, path: &[Place], cx: &Context<PlayerView>) -> impl IntoElement {
    let items: [(&'static str, &'static str, Option<Place>); 7] = [
        ("rail-home", "Home", Some(Place::Home)),
        ("rail-media", "Videos", Some(Place::Videos)),
        ("rail-music", "Music", Some(Place::Music)),
        ("rail-stream", "Network", Some(Place::Network)),
        ("rail-playlist", "Playlists", Some(Place::Playlists)),
        ("rail-history", "Recent", None),
        ("rail-add", "Add item", None),
    ];

    let hover = theme.hover;
    let mut panel = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(201.))
        .h_full()
        .p(px(8.))
        .rounded(px(8.))
        .bg(theme.sidebar_background);

    for (name, label, target) in items {
        let active = target == Some(path[0]);
        let mut row = div()
            .id(label)
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(40.))
            .px(px(12.))
            .rounded(px(4.))
            .text_size(px(14.))
            .text_color(if active {
                theme.fg_bright
            } else {
                theme.fg_primary
            })
            .hover(move |style| style.bg(hover))
            .child(icon(
                if active { active_name(name) } else { name },
                px(24.),
                if active {
                    theme.accent
                } else {
                    theme.fg_secondary
                },
            ))
            .child(label);
        if active {
            row = row.bg(theme.hover);
        }
        if let Some(target) = target {
            row = row
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.browse = true;
                    this.sidebar = vec![target];
                    this.folder_listings.clear();
                    this.open_playlist = None;
                    cx.notify();
                }));
        }
        panel = panel.child(row);
    }

    div().flex_none().h_full().p(px(8.)).pr(px(0.)).child(panel)
}

/// The header above the browser's content: back and forward, the path, how
/// many items there are, and the sort, view and search buttons.
pub fn browse_header(
    theme: &Theme,
    path: &[Place],
    count: usize,
    can_go_back: bool,
    search: Option<&str>,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let mut crumbs = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .text_size(px(16.));
    for (index, place) in path.iter().enumerate() {
        if index > 0 {
            crumbs = crumbs.child(separator(theme));
        }
        let last = index + 1 == path.len();
        crumbs = crumbs.child(
            div()
                .text_color(if last {
                    theme.fg_bright
                } else {
                    theme.fg_secondary
                })
                .when(last, |crumb| crumb.font_weight(FontWeight::MEDIUM))
                .child(place.label()),
        );
    }

    let field = div()
        .id("browse-search")
        .flex()
        .items_center()
        .gap(px(10.))
        .w(px(245.))
        .h(px(34.))
        .px(px(8.))
        .rounded(px(6.))
        .bg(theme.settings_search)
        .cursor_pointer()
        .text_sm()
        .text_color(match search {
            Some(query) if !query.is_empty() => theme.fg_primary,
            _ => theme.fg_disabled,
        })
        .child(icon("sidebar-search", px(24.), theme.fg_tertiary))
        .child(match search {
            Some(query) if !query.is_empty() => query.to_string(),
            _ => "Search".to_string(),
        })
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.search = match this.search {
                Some(_) => None,
                None => Some(String::new()),
            };
            cx.notify();
        }));

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(20.))
        .w_full()
        .h(px(40.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(back_button(theme, can_go_back, cx))
                        .child(icon("arrow-right", px(24.), theme.fg_secondary).opacity(0.3)),
                )
                .child(crumbs),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_tertiary)
                        .child(format!("{count} items")),
                )
                .child(menu_button(
                    icon("sidebar-sort", px(24.), theme.fg_secondary),
                    Kind::Sort,
                    cx,
                ))
                .child(menu_button(
                    icon("sidebar-view", px(24.), theme.fg_secondary),
                    Kind::View,
                    cx,
                ))
                .child(field)
                .child(menu_button(
                    icon("plus", px(24.), theme.fg_secondary),
                    menu::kind_for_place(path[path.len() - 1]),
                    cx,
                ))
                .child(icon("header-more", px(24.), theme.fg_secondary)),
        )
}

/// The back arrow. It goes up one level, and does nothing at a root.
fn back_button(theme: &Theme, can_go_back: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    let mut back = div().id("sidebar-back").flex().items_center().child(icon(
        "arrow-left",
        px(24.),
        theme.fg_secondary,
    ));
    if can_go_back {
        back = back
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.browse = true;
                // Leave an opened folder first, then go up a sidebar level.
                if this.open_playlist.take().is_none() && this.folder_listings.pop().is_none() {
                    this.sidebar.pop();
                }
                cx.notify();
            }));
    }
    back
}

fn rail(theme: &Theme, path: &[Place], cx: &Context<PlayerView>) -> impl IntoElement {
    // Each icon opens a root place. The last two do nothing yet.
    let items: [(&'static str, Option<Place>); 7] = [
        ("rail-home", Some(Place::Home)),
        ("rail-media", Some(Place::Videos)),
        ("rail-music", Some(Place::Music)),
        ("rail-stream", Some(Place::Network)),
        ("rail-playlist", Some(Place::Playlists)),
        ("rail-history", None),
        ("rail-add", None),
    ];

    // The rail only lights up at a root. Deeper screens show no active icon.
    let at_root = path.len() == 1;
    let hover = theme.hover;
    let accent = theme.accent;
    let inactive = theme.fg_secondary;

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(14.))
        .w(RAIL_WIDTH)
        .h_full()
        .py(px(8.))
        .bg(theme.rail_background)
        .children(items.into_iter().map(|(name, target)| {
            let active = at_root && target == Some(path[0]);
            let color = if active { accent } else { inactive };
            let name = if active { active_name(name) } else { name };
            let mut item = div()
                .id(name)
                .flex()
                .items_center()
                .justify_center()
                .p(px(4.))
                .rounded(px(4.))
                .hover(move |style| style.bg(hover))
                .child(icon(name, px(24.), color));

            if let Some(target) = target {
                item = item
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.browse = true;
                        this.sidebar = vec![target];
                        this.folder_listings.clear();
                        this.open_playlist = None;
                        cx.notify();
                    }));
            }
            item
        }))
}

fn panel(
    theme: &Theme,
    path: &[Place],
    can_go_back: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let current = path[path.len() - 1];

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(PANEL_WIDTH)
        .h_full()
        .gap(px(17.))
        .p(px(20.))
        .bg(theme.sidebar_background)
        .child(header(theme, path, can_go_back, cx))
        .child(sub_header(theme, current, cx))
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(
            div()
                .id("sidebar-content")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        if let Some(place) = this.sidebar.last().copied() {
                            this.menu = Some(Opened {
                                kind: menu::kind_for_place(place),
                                position: event.position,
                            });
                            cx.notify();
                        }
                    }),
                )
                .child(content(theme, current, cx)),
        )
}

fn header(
    theme: &Theme,
    path: &[Place],
    can_go_back: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(back_button(theme, can_go_back, cx))
                .child(icon("arrow-right", px(24.), theme.fg_secondary).opacity(0.3)),
        )
        .child(title(theme, path))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(icon("header-more", px(24.), theme.fg_secondary))
                .child(icon("header-open", px(24.), theme.fg_secondary)),
        )
}

/// The path as a breadcrumb. Only the last two places are shown, with "..."
/// in front when there are more.
fn title(theme: &Theme, path: &[Place]) -> impl IntoElement {
    let shown = &path[path.len().saturating_sub(2)..];

    let mut crumbs = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(16.))
        .text_color(theme.fg_secondary);

    if path.len() > 2 {
        crumbs = crumbs.child("...").child(separator(theme));
    }
    for (index, place) in shown.iter().enumerate() {
        if index > 0 {
            crumbs = crumbs.child(separator(theme));
        }
        crumbs = crumbs.child(place.label());
    }
    crumbs
}

fn separator(theme: &Theme) -> impl IntoElement {
    div()
        .text_size(px(8.))
        .text_color(theme.fg_disabled)
        .child("▸")
}

fn sub_header(theme: &Theme, current: Place, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(24.))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(current.count()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(menu_button(
                    icon("sidebar-sort", px(24.), theme.fg_secondary),
                    Kind::Sort,
                    cx,
                ))
                .child(menu_button(
                    icon("sidebar-view", px(24.), theme.fg_secondary),
                    Kind::View,
                    cx,
                ))
                .child(
                    div()
                        .id("sidebar-search-toggle")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.search = match this.search {
                                Some(_) => None,
                                None => Some(String::new()),
                            };
                            this.browse = true;
                            cx.notify();
                        }))
                        .child(icon("sidebar-search", px(24.), theme.fg_secondary)),
                ),
        )
}

fn content(theme: &Theme, current: Place, cx: &Context<PlayerView>) -> AnyElement {
    match current {
        Place::Home => home(theme, cx).into_any_element(),
        Place::Videos => {
            let mut rows = vec![add_row(theme)];
            for entry in &media::library(cx).entries {
                rows.push(if entry.is_dir {
                    media_folder_row(theme, cx, entry.name.clone(), entry.path.clone())
                } else {
                    list_row(
                        theme,
                        entry.name.clone(),
                        icon("rail-media", px(24.), theme.fg_secondary),
                        theme.fg_primary,
                    )
                    .into_any_element()
                });
            }
            list(rows).into_any_element()
        }
        Place::Shows => list(vec![
            add_row(theme),
            folder_row(theme, cx, "The Wand", Some(Place::TheWand)),
        ])
        .into_any_element(),
        Place::TheWand => list(vec![
            add_row(theme),
            folder_row(theme, cx, "S01", Some(Place::Season1)),
            folder_row(theme, cx, "S02", None),
        ])
        .into_any_element(),
        Place::Season1 => episodes(theme).into_any_element(),
        Place::Music => {
            let mut rows = vec![music_folder_row(theme, cx)];
            for entry in media::music(cx) {
                rows.push(song_row(theme, cx, entry.name.clone(), entry.path.clone()));
            }
            list(rows).into_any_element()
        }
        Place::Network => {
            let mut rows = vec![network_add_row(theme, cx)];
            for url in streams::list(cx) {
                rows.push(stream_row(theme, cx, url));
            }
            list(rows).into_any_element()
        }
        Place::Playlists => {
            let create = list_row(
                theme,
                "Create playlist",
                icon("plus", px(24.), theme.fg_tertiary),
                theme.fg_tertiary,
            )
            .cursor_pointer()
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| dialog::open(cx, Dialog::Playlist)))
            .into_any_element();
            let mut rows = vec![create];
            for playlist in playlists::list(cx) {
                rows.push(saved_playlist_row(theme, cx, playlist.name));
            }
            list(rows).into_any_element()
        }
    }
}

/// An icon that opens a menu where it was pressed.
fn menu_button(glyph: impl IntoElement, kind: Kind, cx: &Context<PlayerView>) -> impl IntoElement {
    div().cursor_pointer().child(glyph).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
            this.menu = Some(Opened {
                kind,
                position: event.position,
            });
            cx.notify();
        }),
    )
}

/// The Music list's first row. Pressing it asks for the music folder.
fn music_folder_row(theme: &Theme, cx: &Context<PlayerView>) -> AnyElement {
    list_row(
        theme,
        "Choose Music Folder",
        icon("plus", px(24.), theme.fg_tertiary),
        theme.fg_tertiary,
    )
    .cursor_pointer()
    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.choose_music_folder(cx)))
    .into_any_element()
}

/// A song in the music folder. Pressing it plays the song.
fn song_row(theme: &Theme, cx: &Context<PlayerView>, name: String, path: PathBuf) -> AnyElement {
    list_row(
        theme,
        name,
        icon("rail-music", px(24.), theme.fg_secondary),
        theme.fg_primary,
    )
    .cursor_pointer()
    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        if engine::open(cx, &path).is_ok() {
            this.browse = false;
            this.loaded = true;
        }
        cx.notify();
    }))
    .into_any_element()
}

/// A saved network stream. Pressing it plays the stream.
fn stream_row(theme: &Theme, cx: &Context<PlayerView>, url: String) -> AnyElement {
    list_row(
        theme,
        url.clone(),
        icon("rail-stream", px(24.), theme.fg_secondary),
        theme.fg_primary,
    )
    .cursor_pointer()
    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        if engine::open_location(cx, &url).is_ok() {
            this.browse = false;
            this.loaded = true;
        }
        cx.notify();
    }))
    .into_any_element()
}

/// The network list's add row, which opens the network stream dialog.
fn network_add_row(theme: &Theme, cx: &Context<PlayerView>) -> AnyElement {
    list_row(
        theme,
        "Add Network Stream",
        icon("plus", px(24.), theme.fg_tertiary),
        theme.fg_tertiary,
    )
    .cursor_pointer()
    .on_click(cx.listener(|_, _: &ClickEvent, _, cx| dialog::open(cx, Dialog::Network)))
    .into_any_element()
}

/// A vertical list of rows with even spacing.
fn list(rows: Vec<AnyElement>) -> impl IntoElement {
    div().flex().flex_col().gap(px(10.)).w_full().children(rows)
}

fn add_row(theme: &Theme) -> AnyElement {
    add_row_labelled(theme, "Add")
}

fn add_row_labelled(theme: &Theme, label: &'static str) -> AnyElement {
    list_row(
        theme,
        label,
        icon("plus", px(24.), theme.fg_tertiary),
        theme.fg_tertiary,
    )
    .into_any_element()
}

/// A row for a folder in the media folder. Pressing it opens the folder in the browser.
fn media_folder_row(
    theme: &Theme,
    cx: &Context<PlayerView>,
    label: String,
    path: PathBuf,
) -> AnyElement {
    list_row(
        theme,
        label,
        icon("folder", px(24.), theme.fg_secondary),
        theme.fg_primary,
    )
    .cursor_pointer()
    .on_click(cx.listener(move |this, _, _, cx| {
        this.browse = true;
        this.open_folder(path.clone());
        cx.notify();
    }))
    .into_any_element()
}

/// A row that opens `place` when pressed, or does nothing if there is no place.
fn folder_row(
    theme: &Theme,
    cx: &Context<PlayerView>,
    label: impl Into<SharedString>,
    place: Option<Place>,
) -> AnyElement {
    let mut row = list_row(
        theme,
        label,
        icon("folder", px(24.), theme.fg_secondary),
        theme.fg_primary,
    );
    if let Some(place) = place {
        row = row
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.browse = true;
                this.sidebar.push(place);
                cx.notify();
            }));
    }
    row.into_any_element()
}

/// A row with a fixed icon from `assets/icons/vlc` and no action.
fn leading_row(theme: &Theme, label: &'static str, icon_name: &'static str) -> AnyElement {
    list_row(
        theme,
        label,
        icon(icon_name, px(24.), theme.fg_secondary),
        theme.fg_primary,
    )
    .into_any_element()
}

/// The Home screen: five sections, each with a chevron to open it.
fn home(theme: &Theme, cx: &Context<PlayerView>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .w_full()
        .child(section_title(theme, "Continue Watching"))
        .child(media_row(theme, "The_Wand_S01E05.mp4", Some(0.3), false))
        .child(media_row(theme, "The_Wand_S01E06.mp4", Some(0.3), false))
        .child(media_row(theme, "The_Wand_S01E07.mp4", Some(0.3), false))
        .child(section_title(theme, "Listen Again"))
        .child(music_row(theme, "untangle - juxtopposed"))
        .child(music_row(theme, "moonlight - juxtopposed"))
        .child(music_row(theme, "black bird - juxtopposed"))
        .child(section_title(theme, "Frequently Visited Folders"))
        .child(folder_row(theme, cx, "Shows", Some(Place::Shows)))
        .child(folder_row(theme, cx, "Films", None))
        .child(folder_row(theme, cx, "Anime", None))
        .child(section_title(theme, "Frequently Visited Playlists"))
        .child(leading_row(theme, "Fav Episodes", "rail-playlist"))
        .child(leading_row(theme, "Coolest Songs", "rail-playlist"))
        .child(leading_row(theme, "Anime Playlist", "rail-playlist"))
        .child(section_title(theme, "Frequently Listened Artists"))
        .child(leading_row(theme, "juxtopposed", "artist"))
}

/// The episode list of season 1. Watched episodes are dimmed and show a full
/// progress bar.
fn episodes(theme: &Theme) -> impl IntoElement {
    let episodes: [(&'static str, Option<f32>, bool); 15] = [
        ("The_Wand_S01E05.mp4", Some(0.3), false),
        ("The_Wand_S01E06.mp4", None, false),
        ("The_Wand_S01E07.mp4", None, false),
        ("The_Wand_S01E08.mp4", None, false),
        ("The_Wand_S01E09.mp4", None, false),
        ("The_Wand_S01E10.mp4", None, false),
        ("The_Wand_S01E11.mp4", None, false),
        ("The_Wand_S01E12.mp4", None, false),
        ("The_Wand_S01E13.mp4", None, false),
        ("The_Wand_S01E14.mp4", None, false),
        ("The_Wand_S01E15.mp4", None, false),
        ("The_Wand_S01E01.mp4", Some(1.0), true),
        ("The_Wand_S01E02.mp4", Some(1.0), true),
        ("The_Wand_S01E03.mp4", Some(1.0), true),
        ("The_Wand_S01E04.mp4", Some(1.0), true),
    ];

    div().flex().flex_col().gap(px(10.)).w_full().children(
        episodes
            .into_iter()
            .map(|(name, progress, watched)| media_row(theme, name, progress, watched)),
    )
}

fn section_title(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.fg_heading)
                .child(label),
        )
        .child(icon("settings-chevron-right", px(24.), theme.fg_secondary))
}

/// A video row: a thumbnail, then its file name. `progress` draws a bar along
/// the thumbnail. Thumbnails are placeholders until images are wired up.
fn media_row(
    theme: &Theme,
    name: &'static str,
    progress: Option<f32>,
    watched: bool,
) -> impl IntoElement {
    let text = if watched {
        theme.fg_tertiary
    } else {
        theme.fg_primary
    };

    div()
        .group(name)
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .child(thumbnail(theme, None, progress))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(text)
                .child(name),
        )
        .child(more_button(theme, name))
}

/// The "..." that appears on a row while it is hovered.
fn more_button(theme: &Theme, group: &'static str) -> impl IntoElement {
    div()
        .invisible()
        .group_hover(group, |style| style.visible())
        .child(icon("header-more", px(24.), theme.fg_secondary))
}

/// A playlist row, with "..." on hover.
/// A saved playlist. Pressing it opens the playlist in the browser.
fn saved_playlist_row(theme: &Theme, cx: &Context<PlayerView>, name: String) -> AnyElement {
    let open = name.clone();
    list_row(
        theme,
        name,
        icon("rail-playlist", px(24.), theme.fg_primary),
        theme.fg_primary,
    )
    .cursor_pointer()
    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        this.open_playlist = Some(open.clone());
        this.browse = true;
        cx.notify();
    }))
    .into_any_element()
}

/// A music row: a square cover with a note, then the track name.
fn music_row(theme: &Theme, name: &'static str) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .child(thumbnail(theme, Some("rail-music"), None))
        .child(div().text_sm().text_color(theme.fg_primary).child(name))
        .into_any_element()
}

/// A square placeholder for a thumbnail, with an optional icon and an optional
/// progress bar along its bottom edge.
fn thumbnail(
    theme: &Theme,
    glyph: Option<&'static str>,
    progress: Option<f32>,
) -> impl IntoElement {
    let mut thumb = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(THUMB_SIZE)
        .rounded(px(2.))
        .bg(theme.settings_option);

    if let Some(glyph) = glyph {
        thumb = thumb.child(icon(glyph, px(18.), theme.fg_secondary));
    }
    if let Some(progress) = progress {
        thumb = thumb.child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .h(px(3.))
                .w(relative(progress))
                .bg(theme.accent),
        );
    }
    thumb
}

/// A row with a leading icon and a label, used for lists and folders.
fn list_row(
    theme: &Theme,
    label: impl Into<SharedString>,
    leading: impl IntoElement,
    color: Hsla,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(label.clone())
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .h(px(32.))
        .px(px(8.))
        .rounded(px(4.))
        .hover(|style| style.bg(theme.hover))
        .child(leading)
        .child(div().text_sm().text_color(color).child(label))
}
