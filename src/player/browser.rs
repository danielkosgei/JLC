//! The library browser, shown in the main area while the sidebar is open, and
//! the miniplayer that keeps a video playing in the corner while browsing.
//!
//! Built from exported PNGs. Thumbnails are placeholders, since the exports
//! use video frames that are not in the project.

use gpui::{prelude::*, *};

use std::{cmp::Ordering, path::PathBuf};

use super::{PlayerView, icon::icon, sidebar::Place};
use crate::{engine, media, playlists, progress, streams, theme::Theme};

/// One thing in a browser list.
#[derive(Clone)]
enum Item {
    /// A folder or playlist. It opens `Place` when there is one.
    Folder(SharedString, Option<Place>),
    /// A video, with its progress, and whether it has been watched.
    Episode(SharedString, Option<f32>, bool),
    /// A music track.
    Track(SharedString),
    /// A network stream, opened by its address.
    Stream(SharedString, String),
    /// A song in the music folder, played from its path.
    Song(SharedString, PathBuf),
    /// A saved playlist, opened by its name.
    Playlist(SharedString, String),
    /// A folder inside the media folder, opened by its path.
    MediaFolder(SharedString, PathBuf),
    /// A video inside the media folder, played from its path. It has its
    /// progress through it, from 0.0 to 1.0, if it has been started, and
    /// whether it has been watched.
    MediaFile(SharedString, PathBuf, Option<f32>, bool),
}

const EPISODES: [(&str, Option<f32>, bool); 15] = [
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

/// What the browser lists for each place. Home is split into sections below.
fn items(
    place: Place,
    cx: &App,
    folder: Option<&[media::Entry]>,
    order: media::Order,
) -> Vec<Item> {
    match place {
        Place::Home => home_items(cx)
            .iter()
            .flat_map(|(_, items)| items.clone())
            .collect(),
        Place::Videos => match folder {
            Some(entries) => media_items(entries, cx, order),
            None => media_items(&media::library(cx).entries, cx, order),
        },
        Place::Shows => vec![Item::Folder("The Wand".into(), Some(Place::TheWand))],
        Place::TheWand => vec![
            Item::Folder("S01".into(), Some(Place::Season1)),
            Item::Folder("S02".into(), None),
        ],
        Place::Season1 => EPISODES
            .iter()
            .map(|(name, progress, watched)| Item::Episode((*name).into(), *progress, *watched))
            .collect(),
        Place::Music => media::music(cx)
            .iter()
            .map(|entry| Item::Song(entry.name.clone().into(), entry.path.clone()))
            .collect(),
        Place::Network => streams::list(cx)
            .into_iter()
            .map(|url| Item::Stream(url.clone().into(), url))
            .collect(),
        Place::Playlists => playlists::list(cx)
            .into_iter()
            .map(|playlist| Item::Playlist(playlist.name.clone().into(), playlist.name))
            .collect(),
    }
}

/// The browser items for the addresses in a playlist: streams, songs and videos.
fn playlist_items(addresses: &[String]) -> Vec<Item> {
    addresses
        .iter()
        .map(|address| {
            if address.contains("://") {
                return Item::Stream(address.clone().into(), address.clone());
            }
            let path = PathBuf::from(address);
            let name: SharedString = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
                .into();
            if media::is_audio(&path) {
                Item::Song(name, path)
            } else {
                Item::MediaFile(name, path, None, false)
            }
        })
        .collect()
}

/// The browser items for the entries of a media folder, in the given order.
fn media_items(entries: &[media::Entry], cx: &App, order: media::Order) -> Vec<Item> {
    let mut sorted: Vec<&media::Entry> = entries.iter().collect();
    sorted.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| compare(a, b, cx, order))
    });

    sorted
        .into_iter()
        .map(|entry| {
            if entry.is_dir {
                Item::MediaFolder(entry.name.clone().into(), entry.path.clone())
            } else {
                let mark = progress::get(cx, &entry.path);
                let fraction = mark
                    .filter(|mark| mark.time > 0)
                    .map(|mark| mark.fraction());
                let watched = mark.is_some_and(|mark| mark.watched());
                Item::MediaFile(
                    entry.name.clone().into(),
                    entry.path.clone(),
                    fraction,
                    watched,
                )
            }
        })
        .collect()
}

/// Orders two media entries. Ties fall back to the title.
fn compare(a: &media::Entry, b: &media::Entry, cx: &App, order: media::Order) -> Ordering {
    let title = |entry: &media::Entry| entry.name.to_lowercase();
    let watched =
        |entry: &media::Entry| progress::get(cx, &entry.path).is_some_and(|mark| mark.watched());
    let by_order = match order {
        media::Order::TitleAscending => title(a).cmp(&title(b)),
        media::Order::TitleDescending => title(b).cmp(&title(a)),
        media::Order::NewestFirst => b.modified.cmp(&a.modified),
        media::Order::OldestFirst => a.modified.cmp(&b.modified),
        media::Order::UnwatchedFirst => watched(a).cmp(&watched(b)),
        media::Order::WatchedFirst => watched(b).cmp(&watched(a)),
    };
    by_order.then_with(|| title(a).cmp(&title(b)))
}

/// How many videos Continue Watching lists.
const CONTINUE_LIMIT: usize = 8;

/// The sections of the Home screen, each with its heading. Continue Watching
/// lists the unfinished videos from real progress. Empty sections are left out.
fn home_items(cx: &App) -> Vec<(&'static str, Vec<Item>)> {
    let continue_watching: Vec<Item> = progress::recent(cx)
        .into_iter()
        .filter(|(_, mark)| !mark.watched() && mark.time > 0)
        .take(CONTINUE_LIMIT)
        .map(|(path, mark)| {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            Item::MediaFile(name.into(), path, Some(mark.fraction()), false)
        })
        .collect();

    vec![
        ("Continue Watching", continue_watching),
        (
            "Listen Again",
            vec![
                Item::Track("untangle - juxtopposed".into()),
                Item::Track("moonlight - juxtopposed".into()),
                Item::Track("black bird - juxtopposed".into()),
            ],
        ),
        (
            "Frequently Visited Folders",
            vec![
                Item::Folder("Shows".into(), Some(Place::Shows)),
                Item::Folder("Films".into(), None),
                Item::Folder("Anime".into(), None),
            ],
        ),
    ]
    .into_iter()
    .filter(|(_, items)| !items.is_empty())
    .collect()
}

/// The browser for the current place. `list` shows small rows instead of cards.
/// What the browser shows and how: the open folder in the media folder, the
/// view, the order of the videos, and a search filter.
pub struct View<'a> {
    pub folder: Option<&'a [media::Entry]>,
    pub list: bool,
    pub order: media::Order,
    pub query: Option<&'a str>,
    /// The items of the playlist that is open, if one is.
    pub playlist: Option<&'a [String]>,
    /// The path to the place shown, for the header.
    pub path: &'a [Place],
    pub can_go_back: bool,
}

/// The browser for the current place.
pub fn browser(
    theme: &Theme,
    place: Place,
    view: View,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let query = view.query.filter(|query| !query.is_empty());
    let mut count = 0;
    let body = if place == Place::Home {
        let mut sections = div().flex().flex_col().gap(px(24.)).w_full();
        for (title, section) in home_items(cx) {
            count += section.len();
            let section = matching(section, query);
            sections = sections.child(section_block(theme, title, &section, view.list, cx));
        }
        sections.into_any_element()
    } else {
        let listed = match view.playlist {
            Some(addresses) => playlist_items(addresses),
            None => items(place, cx, view.folder, view.order),
        };
        count = listed.len();
        let listed = matching(listed, query);
        if listed.is_empty() {
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child("Nothing here yet.")
                .into_any_element()
        } else {
            section_block(theme, "", &listed, view.list, cx).into_any_element()
        }
    };

    let mut column = div().flex().flex_col().gap(px(16.)).child(body);
    if let Some(query) = view.query {
        column = column.child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(format!("Search: {query}")),
        );
    }

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h_full()
        .px(px(20.))
        .pt(px(8.))
        .bg(theme.background)
        .child(super::sidebar::browse_header(
            theme,
            view.path,
            count,
            view.can_go_back,
            view.query,
            cx,
        ))
        .child(div().h(px(1.)).w_full().mt(px(12.)).bg(theme.divider))
        .child(
            div()
                .id("browser")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .py(px(20.))
                .child(column),
        )
}

/// The items whose names contain the search text, ignoring case.
fn matching(items: Vec<Item>, query: Option<&str>) -> Vec<Item> {
    let Some(query) = query else {
        return items;
    };
    let query = query.to_lowercase();
    items
        .into_iter()
        .filter(|item| parts(item.clone()).0.to_lowercase().contains(&query))
        .collect()
}

/// A heading, if there is one, and the items under it.
fn section_block(
    theme: &Theme,
    title: &'static str,
    items: &[Item],
    list: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let mut block = div().flex().flex_col().gap(px(12.)).w_full();

    if !title.is_empty() {
        block = block.child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.fg_heading)
                .child(title),
        );
    }

    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap_x(px(20.))
        .gap_y(px(40.))
        .w_full();
    for item in items {
        grid = grid.child(if list {
            list_item(theme, item.clone(), cx).into_any_element()
        } else {
            card(theme, item.clone(), cx).into_any_element()
        });
    }
    block.child(grid)
}

/// What pressing an item does: a folder opens deeper, and media plays.
fn press(
    item: Item,
    cx: &Context<PlayerView>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |this, _: &ClickEvent, _, cx| {
        match &item {
            // A video opens in the player. Only files in the media folder play.
            Item::Episode(name, ..) => {
                if let Some(path) = media::file_path(cx, name)
                    && engine::open(cx, &path).is_ok()
                {
                    this.browse = false;
                    this.loaded = true;
                }
            }
            Item::MediaFile(_, path, ..) => {
                if engine::open(cx, path).is_ok() {
                    this.browse = false;
                    this.loaded = true;
                }
            }
            Item::MediaFolder(_, path) => this.open_folder(path.clone()),
            Item::Song(_, path) => {
                if engine::open(cx, path).is_ok() {
                    this.browse = false;
                    this.loaded = true;
                }
            }
            Item::Playlist(_, name) => this.open_playlist = Some(name.clone()),
            Item::Stream(_, url) => {
                if engine::open_location(cx, url).is_ok() {
                    this.browse = false;
                    this.loaded = true;
                }
            }
            Item::Folder(_, Some(place)) => this.sidebar.push(*place),
            _ => {}
        }
        cx.notify();
    })
}

/// The label and progress shown under or over a thumbnail.
fn parts(item: Item) -> (SharedString, Option<f32>, bool) {
    match item {
        Item::Folder(name, _) => (name, None, false),
        Item::MediaFolder(name, _) => (name, None, false),
        Item::Stream(name, _) => (name, None, false),
        Item::Song(name, _) => (name, None, false),
        Item::Playlist(name, _) => (name, None, false),
        Item::MediaFile(name, _, fraction, watched) => (name, fraction, watched),
        Item::Episode(name, progress, watched) => (name, progress, watched),
        Item::Track(name) => (name, None, false),
    }
}

/// A large card with a thumbnail and its name below.
fn card(theme: &Theme, item: Item, cx: &Context<PlayerView>) -> impl IntoElement {
    let (name, progress, watched) = parts(item.clone());
    let label = if watched {
        theme.fg_tertiary
    } else {
        theme.fg_primary
    };

    let mut thumb = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .w(px(316.))
        .h(px(178.))
        .rounded(px(8.))
        .bg(theme.settings_search);

    match item {
        Item::Folder(..) | Item::MediaFolder(..) => {
            thumb = thumb.child(icon("folder", px(48.), theme.fg_secondary));
        }
        Item::Track(_) | Item::Song(..) => {
            thumb = thumb.child(icon("rail-music", px(48.), theme.fg_secondary));
        }
        Item::Playlist(..) => {
            thumb = thumb.child(icon("rail-playlist", px(48.), theme.fg_secondary));
        }
        Item::Stream(..) => {
            thumb = thumb.child(icon("rail-stream", px(48.), theme.fg_secondary));
        }
        Item::Episode(..) | Item::MediaFile(..) => {}
    }
    if let Some(progress) = progress {
        thumb = thumb.child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .h(px(4.))
                .w(relative(progress))
                .bg(theme.accent),
        );
    }

    div()
        .id(name.clone())
        .flex()
        .flex_col()
        .gap(px(8.))
        .w(px(316.))
        .cursor_pointer()
        .on_click(press(item, cx))
        .child(thumb)
        .child(div().text_sm().text_color(label).child(name))
}

/// A small row with a thumbnail, used in list view.
fn list_item(theme: &Theme, item: Item, cx: &Context<PlayerView>) -> impl IntoElement {
    let (name, progress, watched) = parts(item.clone());
    let label = if watched {
        theme.fg_tertiary
    } else {
        theme.fg_primary
    };

    let mut thumb = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(32.))
        .rounded(px(2.))
        .bg(theme.settings_search);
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

    div()
        .id(name.clone())
        .flex()
        .items_center()
        .gap(px(10.))
        .w(relative(0.25))
        .p(px(6.))
        .cursor_pointer()
        .on_click(press(item, cx))
        .child(thumb)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(label)
                .child(name),
        )
}

/// The miniplayer: a card in a bottom corner that keeps playing while the
/// browser is open. It sits on the left in list view and the right in grid
/// view, as in the exports. `queue` adds the queue above the video. `audio`
/// shows the audio-only layout, with its controls always visible.
#[allow(clippy::too_many_arguments)]
pub fn mini(
    theme: &Theme,
    queue: bool,
    audio: bool,
    playing: bool,
    position: f32,
    title: &str,
    left: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let mut card = div()
        .absolute()
        .bottom(px(20.))
        .w(px(386.))
        .flex()
        .flex_col()
        .rounded(px(8.))
        .overflow_hidden()
        .bg(theme.controls_background);
    card = if left {
        card.left(px(20.))
    } else {
        card.right(px(20.))
    };

    if queue {
        card = card.child(queue_list(theme));
    }

    card.child(mini_video(theme, audio, playing, cx))
        .child(
            div()
                .mx(px(10.))
                .mt(px(8.))
                .h(px(6.))
                .rounded(px(3.))
                .bg(theme.seek_track)
                .child(
                    div()
                        .h_full()
                        .w(relative(position))
                        .rounded(px(3.))
                        .bg(theme.seek_played),
                ),
        )
        .child(
            div()
                .px(px(14.))
                .pt(px(12.))
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(title.to_string()),
        )
        .child(mini_footer(theme, queue, cx))
}

/// The video inside the miniplayer. Its controls appear while hovered, or
/// always in the audio-only layout.
fn mini_video(
    theme: &Theme,
    audio: bool,
    playing: bool,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    let close = cx.listener(|this, _: &ClickEvent, _, cx| {
        engine::stop(cx);
        this.loaded = false;
        cx.notify();
    });
    let back = cx.listener(|this, _: &ClickEvent, _, cx| {
        this.browse = false;
        cx.notify();
    });
    let toggle = cx.listener(|_, _: &ClickEvent, _, cx| {
        engine::toggle_play(cx);
        cx.notify();
    });

    let background = if audio {
        theme.controls_background
    } else {
        theme.video_background
    };

    // Video shows the controls on hover. Audio keeps them visible.
    let mut controls = div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .justify_between()
        .p(px(14.));
    if !audio {
        controls = controls
            .invisible()
            .group_hover("mini-video", |style| style.visible());
    }

    let play_icon = if playing { "pause" } else { "play" };
    let transport = div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(26.))
        .child(icon("prev", px(26.), theme.fg_primary))
        .child(
            div()
                .id("mini-play")
                .cursor_pointer()
                .text_size(px(22.))
                .text_color(theme.fg_primary)
                .child(icon(play_icon, px(22.), theme.fg_primary))
                .on_click(toggle),
        )
        .child(icon("next", px(26.), theme.fg_primary));

    controls = controls.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .id("mini-close")
                    .cursor_pointer()
                    .text_color(theme.fg_primary)
                    .child(icon("close", px(14.), theme.fg_primary))
                    .on_click(close),
            )
            .child(
                div()
                    .id("mini-back")
                    .cursor_pointer()
                    .child(icon("header-open", px(20.), theme.fg_primary))
                    .on_click(back),
            ),
    );
    controls = controls.child(transport);

    div()
        .group("mini-video")
        .relative()
        .w_full()
        .h(px(216.))
        .bg(background)
        .child(controls)
}

fn mini_footer(theme: &Theme, queue: bool, cx: &Context<PlayerView>) -> impl IntoElement {
    let list_color = if queue {
        theme.accent
    } else {
        theme.fg_secondary
    };

    div()
        .flex()
        .items_center()
        .justify_between()
        .px(px(14.))
        .py(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(icon("folder", px(20.), theme.fg_secondary))
                .child("S01")
                .child(icon("artist", px(20.), theme.fg_secondary))
                .child("S01"),
        )
        .child(
            div()
                .id("mini-queue")
                .cursor_pointer()
                .child(icon("ctl-queue", px(20.), list_color))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.mini_queue = !this.mini_queue;
                    cx.notify();
                })),
        )
}

/// The queue shown above the miniplayer's video.
fn queue_list(theme: &Theme) -> impl IntoElement {
    let rows = [
        ("The_Wand_S01E11.mp4", "23:06"),
        ("The_Wand_S01E12.mp4", "24:18"),
        ("The_Wand_S01E13.mp4", "25:00"),
        ("The_Wand_S01E14.mp4", "22:35"),
    ];

    let mut list = div()
        .flex()
        .flex_col()
        .py(px(8.))
        .px(px(14.))
        .gap(px(4.))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child("4 items - 2h 3m"),
        );
    for (name, time) in rows {
        list = list.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(28.))
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(name)
                .child(div().text_color(theme.fg_tertiary).child(time)),
        );
    }
    list
}
