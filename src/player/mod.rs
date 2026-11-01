//! The main player screen, from the `Player` frame in the VLC Redesign file.

mod browser;
mod caption;
mod controls;
mod customize;
pub(crate) mod effects;
pub mod icon;
pub mod layout;
mod menu;
mod panels;
mod sidebar;
mod top_bar;

use gpui::{prelude::*, *};

use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use crate::{
    engine, media, playlists,
    theme::{ActiveTheme, Theme},
};
use menu::{Kind, Opened};
use sidebar::Place;

/// How far `,` steps back, in milliseconds: one frame at 25 fps.
const FRAME_MILLIS: i64 = 40;

/// The whole player window: top bar, sidebar beside the video, and controls.
/// It holds the sidebar's current view, so the rail icons can switch it.
pub struct PlayerView {
    /// The window title last set, so it is only set again when it changes.
    shown_title: String,
    /// The video the window last went fullscreen for, so it goes fullscreen once per video.
    fullscreened_for: Option<std::path::PathBuf>,
    sidebar: Vec<Place>,
    menu: Option<Opened>,
    bar: controls::Bar,
    /// Whether the seek bar shows the subtitle timeline.
    subtitle_timeline: bool,
    /// The panel open above the controls bar, if any.
    panel: Option<panels::Panel>,
    /// The expanded effect section in the quick-settings panel, if any.
    effect: Option<effects::Effect>,
    /// The dropdown whose option list is open in the quick-settings panel.
    open_select: Option<panels::Select>,
    /// Whether the sidebar is shown.
    sidebar_open: bool,
    /// Whether the top bar, sidebar and controls are hidden.
    hide_ui: bool,
    /// The bottom bar layout being edited in the customize overlay, while it is open.
    customizing: Option<layout::Layout>,
    /// Whether the library browser fills the main area instead of the video.
    browse: bool,
    /// Whether a video has been started, so the miniplayer has something to show.
    loaded: bool,
    /// Whether the miniplayer shows its queue.
    mini_queue: bool,
    /// Whether the browser lists rows instead of cards.
    list_mode: bool,
    volume_track: controls::TrackBounds,
    /// The entries of each folder opened in the media folder, outermost first.
    folder_listings: Vec<Vec<media::Entry>>,
    /// How the media folder's videos are ordered.
    order: media::Order,
    /// The search text, while search is open.
    search: Option<String>,
    /// The playlist open in the browser, by name, if one is.
    open_playlist: Option<String>,
    /// Where the seek bar was last painted, for turning clicks into positions.
    seek_track: controls::TrackBounds,
    /// The file the window was last sized to, so it is sized once per video.
    fitted: Option<std::path::PathBuf>,
    /// Takes the keyboard shortcuts while the player is shown.
    focus: FocusHandle,
    /// Whether the top bar and controls are hidden because the pointer is still.
    controls_hidden: bool,
    /// When the pointer last moved over the player.
    pointer_moved_at: Instant,
    /// Whether the timer that hides the controls is running.
    hide_timer_running: bool,
    /// Whether the window was fullscreen when last drawn.
    fullscreen: bool,
}

/// How often the timer checks whether the pointer has been still long enough.
const HIDE_CHECK_INTERVAL: Duration = Duration::from_millis(250);

impl PlayerView {
    /// Sets the volume from a pointer position along the volume bar.
    fn set_volume_from(&mut self, x: Pixels, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let fraction = ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        engine::set_volume(cx, controls::fraction_to_volume(fraction).round() as i32);
    }

    /// Sets the position from a pointer position along the seek bar.
    fn seek_to_from(&mut self, x: Pixels, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let fraction = ((x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        engine::seek_to(cx, fraction);
    }

    /// Asks for media files, and plays the first one picked.
    fn open_files(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                this.update(cx, |view, cx| {
                    if let Some(first) = paths.first()
                        && engine::open(cx, first).is_ok()
                    {
                        view.browse = false;
                        view.loaded = true;
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Asks for a folder, and makes it the media folder shown in Videos.
    fn open_folder_picker(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await
                && let Some(folder) = paths.into_iter().next()
            {
                this.update(cx, |view, cx| {
                    media::choose_folder(cx, folder);
                    view.folder_listings.clear();
                    view.sidebar = vec![Place::Videos];
                    view.browse = true;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Asks for the music folder, and reads it once the user picks one.
    fn choose_music_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await
                && let Some(folder) = paths.into_iter().next()
            {
                this.update(cx, |_, cx| {
                    media::set_music_folder(cx, folder);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Opens a folder in the media folder. Its entries are read once, here,
    /// so redrawing the browser doesn't read the disk.
    fn open_folder(&mut self, path: std::path::PathBuf) {
        self.folder_listings.push(media::scan(&path));
    }

    /// The handle that takes keyboard focus for the shortcuts.
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// Opens on the Playlists view, as in the main design.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            shown_title: String::new(),
            fullscreened_for: None,
            sidebar: vec![Place::Playlists],
            menu: None,
            bar: controls::Bar::Standard,
            subtitle_timeline: false,
            panel: None,
            effect: None,
            open_select: None,
            sidebar_open: true,
            hide_ui: false,
            customizing: None,
            browse: false,
            loaded: false,
            mini_queue: false,
            list_mode: false,
            volume_track: Rc::new(Cell::new(None)),
            folder_listings: Vec::new(),
            order: media::Order::default(),
            search: None,
            open_playlist: None,
            seek_track: Rc::new(Cell::new(None)),
            fitted: None,
            focus: cx.focus_handle(),
            controls_hidden: false,
            pointer_moved_at: Instant::now(),
            hide_timer_running: false,
            fullscreen: false,
        }
    }

    /// Shows the controls again, and starts the timer that hides them once the
    /// pointer has been still for a while.
    fn pointer_moved(&mut self, cx: &mut Context<Self>) {
        self.pointer_moved_at = Instant::now();
        if self.controls_hidden {
            self.controls_hidden = false;
            cx.notify();
        }
        if self.hide_timer_running {
            return;
        }
        self.hide_timer_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(HIDE_CHECK_INTERVAL).await;
                let keep_going = this
                    .update(cx, |view, cx| view.check_hide(cx))
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    /// Hides the controls if the pointer has been still long enough and the
    /// setting asks for it. Returns whether the timer should keep running.
    fn check_hide(&mut self, cx: &mut Context<Self>) -> bool {
        let choice = crate::prefs::hide_controls();
        let applies = match choice.as_str() {
            "Always" => engine::snapshot(cx).playing(),
            "In fullscreen only" => self.fullscreen && engine::snapshot(cx).playing(),
            _ => false,
        };
        if !applies {
            // Nothing to hide: show the controls, and let the timer stop until the
            // pointer moves again.
            self.hide_timer_running = false;
            if self.controls_hidden {
                self.controls_hidden = false;
                cx.notify();
            }
            return false;
        }
        if !self.controls_hidden && self.pointer_moved_at.elapsed() >= crate::prefs::hide_after() {
            self.controls_hidden = true;
            cx.notify();
        }
        true
    }

    /// Sizes the window to a video that has just started: the video at its own
    /// size, plus the bars and sidebar around it, and no bigger than the screen.
    fn fit_window_to(
        &mut self,
        video: Size<DevicePixels>,
        bar_height: Pixels,
        window: &mut Window,
        cx: &App,
    ) {
        if window.is_fullscreen() || window.is_maximized() || self.browse {
            return;
        }
        if !crate::prefs::load().is_none_or(|prefs| prefs.resize_to_video) {
            return;
        }
        let scale = window.scale_factor();
        let (mut width, mut height) = (video.width.0 as f32 / scale, video.height.0 as f32 / scale);
        if width < 1.0 || height < 1.0 {
            return;
        }
        // The window around the video: top bar, controls, and the sidebar if shown.
        let chrome_height = 40.0 + f32::from(bar_height);
        let chrome_width = 0.0;
        if let Some(display) = window.display(cx) {
            let screen = display.bounds().size;
            let room_width = f32::from(screen.width) * 0.95 - chrome_width;
            let room_height = f32::from(screen.height) * 0.9 - chrome_height;
            let shrink = (room_width / width).min(room_height / height).min(1.0);
            width *= shrink;
            height *= shrink;
        }
        // Keep the controls usable for very small videos.
        let target = size(
            px((width + chrome_width).max(640.0)),
            px((height + chrome_height).max(360.0)),
        );
        window.resize(target);
    }

    /// Runs a control placed in the bottom bar.
    fn run_control(&mut self, control: layout::Control, cx: &mut Context<Self>) {
        use layout::Control;
        match control {
            Control::Spacer
            | Control::Divider
            | Control::FileName
            | Control::FolderName
            | Control::Location
            | Control::Title
            | Control::Menu
            | Control::Fullscreen => {}
            Control::SidebarToggle => self.sidebar_open = !self.sidebar_open,
            Control::Backward10 => engine::seek_by(cx, -10_000),
            Control::Forward10 => engine::seek_by(cx, 10_000),
            Control::Backward15 => engine::seek_by(cx, -engine::SKIP_SEEK),
            Control::Forward15 => engine::seek_by(cx, engine::SKIP_SEEK),
            Control::Stop => engine::stop(cx),
            Control::Snapshot => {
                if let Err(reason) = engine::take_snapshot(cx) {
                    crate::logfile::error(format_args!("snapshot failed: {reason}"));
                }
            }
            Control::Sidebar => self.sidebar_open = !self.sidebar_open,
            Control::Home => self.open_place(Place::Home),
            Control::Playlists => self.open_place(Place::Playlists),
            Control::Settings => crate::settings::open_window(cx),
            Control::Quit => cx.quit(),
        }
        cx.notify();
    }

    /// Shows a place in the sidebar and the browser, leaving any open folder.
    fn open_place(&mut self, place: Place) {
        self.sidebar = vec![place];
        self.folder_listings.clear();
        self.open_playlist = None;
        self.browse = true;
    }

    /// The keyboard shortcuts from the onboarding page, plus mute.
    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        // Ctrl with an arrow key is a skip, so only the other keys leave it out.
        let is_skip = matches!(event.keystroke.key.as_str(), "left" | "right");
        if (modifiers.control && !is_skip) || modifiers.alt || modifiers.platform {
            return;
        }

        // While search is open, typing goes to the search text, not the shortcuts.
        if self.search.is_some() {
            match event.keystroke.key.as_str() {
                "escape" => self.search = None,
                "backspace" => {
                    if let Some(query) = self.search.as_mut() {
                        query.pop();
                    }
                }
                _ => {
                    if let (Some(query), Some(text)) =
                        (self.search.as_mut(), event.keystroke.key_char.as_deref())
                    {
                        query.push_str(text);
                    }
                }
            }
            cx.notify();
            return;
        }

        let playback = engine::snapshot(cx);
        let step = crate::prefs::volume_step() as i32;
        match event.keystroke.key.as_str() {
            "space" => engine::toggle_play(cx),
            "left" | "right" => {
                let direction = if event.keystroke.key == "left" { -1 } else { 1 };
                let length = match (modifiers.control, modifiers.shift) {
                    (true, true) => Some(crate::prefs::SkipLength::Long),
                    (true, false) => Some(crate::prefs::SkipLength::Medium),
                    (false, true) => Some(crate::prefs::SkipLength::VeryShort),
                    (false, false) => None,
                };
                let millis = match length {
                    Some(length) => crate::prefs::skip_millis(length),
                    None => crate::prefs::short_skip_millis(),
                };
                engine::seek_by(cx, direction * millis);
            }
            "up" => engine::set_volume(cx, playback.volume + step),
            "down" => engine::set_volume(cx, playback.volume - step),
            "m" => engine::set_muted(cx, !playback.muted),
            "f" => window.toggle_fullscreen(),
            "l" => self.browse = !self.browse,
            "q" => {
                self.panel = panels::toggle(self.panel, panels::Panel::Queue(panels::Queue::Items))
            }
            "v" => engine::cycle_subtitles(cx),
            "b" => engine::cycle_audio(cx),
            "s" if modifiers.shift => match engine::take_snapshot(cx) {
                Ok(path) => {
                    crate::logfile::info(format_args!("snapshot saved to {}", path.display()))
                }
                Err(reason) => crate::logfile::error(format_args!("snapshot failed: {reason}")),
            },
            _ => match event.keystroke.key_char.as_deref() {
                Some("<") => {
                    engine::step(cx, -1);
                }
                Some(">") => {
                    engine::step(cx, 1);
                }
                Some(".") => engine::next_frame(cx),
                // A frame at 25 fps. The exact frame rate isn't read from the file yet.
                Some(",") => engine::seek_by(cx, -FRAME_MILLIS),
                _ => return,
            },
        }
        cx.notify();
    }
}

/// The window title: the file's name first when the setting asks for it.
fn window_title(cx: &App) -> String {
    let names = controls::Names::of(cx);
    if crate::prefs::file_name_in_title() && !names.file.is_empty() {
        format!("{} - {}", names.file, env!("APP_NAME"))
    } else {
        env!("APP_NAME").to_string()
    }
}

impl Render for PlayerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Frames the engine replaced are freed here, since only a window can free them.
        for old in engine::take_retired(cx) {
            let _ = window.drop_image(old);
        }
        self.fullscreen = window.is_fullscreen();
        let frame = engine::frame(cx);
        let notice = engine::notice(cx);
        let title = window_title(cx);
        if title != self.shown_title {
            window.set_window_title(&title);
            self.shown_title = title;
        }
        let snapshot = engine::snapshot(cx);
        if snapshot.state == libvlc::State::Playing
            && let Some(current) = snapshot.current
            && self.fullscreened_for.as_ref() != Some(&current)
        {
            self.fullscreened_for = Some(current);
            if crate::prefs::start_fullscreen() && !window.is_fullscreen() {
                window.toggle_fullscreen();
            }
        }
        // The track lists are read from the engine only while a panel shows them.
        let tracks = if self.panel.is_some() {
            engine::tracks(cx)
        } else {
            engine::Tracks::default()
        };
        let queue_items = if self.panel.is_some() {
            engine::queue(cx)
        } else {
            Vec::new()
        };
        let playlist_addresses = self
            .open_playlist
            .as_ref()
            .map(|name| playlists::items(cx, name));
        let theme = cx.theme();

        // With the interface hidden, only the video fills the window. A click
        // brings the interface back.
        if self.hide_ui {
            return div()
                .relative()
                .size_full()
                .bg(theme.video_background)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, _, cx| {
                        this.hide_ui = false;
                        cx.notify();
                    }),
                );
        }

        let playback = engine::snapshot(cx);
        let bar_layout = self
            .customizing
            .clone()
            .unwrap_or_else(|| layout::current(cx));
        // The bar is two rows tall once the user has put controls on it.
        let bar_height = if bar_layout.customized() {
            px(theme.sizes.seek_row_height + theme.sizes.controls_row_height)
        } else {
            px(theme.sizes.controls_height)
        };

        // A video that has just started sets the size of the window.
        if let (Some(image), Some(current)) = (frame.as_ref(), playback.current.as_ref())
            && self.fitted.as_ref() != Some(current)
        {
            self.fitted = Some(current.clone());
            // Most people want the sidebar out of the way while they watch.
            self.sidebar_open = false;
            self.fit_window_to(image.size(0), bar_height, window, cx);
        }

        let names = controls::Names::of(cx);
        let bar_info = top_bar::Bar {
            layout: &bar_layout,
            customizing: self.customizing.is_some(),
            browsing: self.browse,
            names: &names,
        };
        // Auto-hide hides the bars while the pointer is still. In fullscreen they can
        // also be kept hidden altogether, by the Show controls in fullscreen setting.
        let chrome_shown =
            !self.controls_hidden && (!self.fullscreen || crate::prefs::show_controls_fullscreen());
        let top = chrome_shown.then(|| top_bar::top_bar(theme, &bar_info, cx));
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, _, cx| this.pointer_moved(cx)))
            .children(top)
            .child(
                div()
                    .flex()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .track_focus(&self.focus)
                    .when(self.browse, |row| {
                        row.child(sidebar::nav(theme, &self.sidebar, cx))
                    })
                    .child(if self.browse {
                        let place = self.sidebar[self.sidebar.len() - 1];
                        browser::browser(
                            theme,
                            place,
                            browser::View {
                                folder: self.folder_listings.last().map(Vec::as_slice),
                                list: self.list_mode,
                                order: self.order,
                                query: self.search.as_deref(),
                                playlist: playlist_addresses.as_deref(),
                                path: &self.sidebar,
                                can_go_back: self.sidebar.len() > 1
                                    || !self.folder_listings.is_empty()
                                    || self.open_playlist.is_some(),
                            },
                            cx,
                        )
                        .into_any_element()
                    } else {
                        video_area(
                            theme,
                            self.bar,
                            frame,
                            notice,
                            &playback.title(),
                            window.viewport_size().height,
                            cx,
                        )
                        .into_any_element()
                    })
                    // Beside a video the sidebar floats over it, so the video keeps
                    // the whole window and the sidebar can be put away.
                    .when(self.sidebar_open && !self.browse, |row| {
                        row.child(div().absolute().top_0().left_0().h_full().child(
                            sidebar::sidebar(
                                theme,
                                &self.sidebar,
                                self.sidebar.len() > 1
                                    || !self.folder_listings.is_empty()
                                    || self.open_playlist.is_some(),
                                cx,
                            ),
                        ))
                    }),
            )
            .when(!self.browse && chrome_shown, |root| {
                root.child(controls::controls(
                    theme,
                    controls::BarState {
                        bar: self.bar,
                        playing: playback.playing(),
                        volume: playback.volume as f32,
                        muted: playback.muted,
                        timeline: self.subtitle_timeline,
                        panel: self.panel,
                        position: playback.position,
                        time: playback.time,
                        length: playback.length,
                    },
                    &self.volume_track,
                    &self.seek_track,
                    self.customizing.as_ref(),
                    cx,
                ))
            })
            .children(
                self.customizing
                    .as_ref()
                    .map(|draft| customize::overlay(theme, draft, cx)),
            )
            .children(self.panel.map(|panel| {
                panels::panel(
                    theme,
                    panel,
                    self.subtitle_timeline,
                    self.effect,
                    self.open_select,
                    &tracks,
                    &queue_items,
                    bar_height,
                    window.viewport_size().height,
                    cx,
                )
            }))
            .when(self.browse && self.loaded, |root| {
                root.child(browser::mini(
                    theme,
                    self.mini_queue,
                    self.bar == controls::Bar::Music,
                    playback.playing(),
                    playback.position,
                    &playback.title(),
                    self.list_mode,
                    cx,
                ))
            })
            .children(
                self.menu
                    .map(|opened| menu::overlay(theme, opened, self.list_mode, self.order, cx)),
            )
    }
}

/// The area beside the sidebar. In music mode it shows the album art and the
/// track name. Right-clicking it opens the video menu.
fn video_area(
    theme: &Theme,
    bar: controls::Bar,
    frame: Option<Arc<RenderImage>>,
    notice: Option<String>,
    title: &str,
    window_height: Pixels,
    cx: &Context<PlayerView>,
) -> impl IntoElement {
    // The album art takes about three quarters of the height between the bars.
    let art = ((window_height - px(94.)) * 0.75).max(px(160.));
    let mut area = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .bg(theme.video_background)
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.menu = Some(Opened {
                    kind: Kind::Video,
                    position: event.position,
                });
                cx.notify();
            }),
        );

    if bar == controls::Bar::Music {
        area = area
            .child(div().size(art).rounded(px(14.)).bg(gpui::rgb(0x000000)))
            .child(
                div()
                    .pt(px(64.))
                    .text_size(px(18.))
                    .text_color(theme.fg_primary)
                    .child(
                        std::path::Path::new(title)
                            .file_stem()
                            .map(|stem| stem.to_string_lossy().into_owned())
                            .unwrap_or_else(|| title.to_string()),
                    ),
            );
    } else if let Some(frame) = frame {
        area = area.child(img(frame).size_full().object_fit(ObjectFit::Contain));
    } else if let Some(message) = notice {
        area = area.child(
            div()
                .px(px(24.))
                .text_center()
                .text_color(theme.fg_secondary)
                .child(message),
        );
    }
    area
}
