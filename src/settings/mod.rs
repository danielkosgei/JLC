//! The Global Settings window, from the `Settings - global` frame in the VLC
//! Redesign file. Only the General page is built so far.

mod audio;
mod controls;
mod general;
mod interface;
mod nav;
mod playback;
mod privacy;
mod slider;
mod video;
mod widgets;

use gpui::{prelude::*, *};

use crate::{
    player::icon::icon,
    theme::{ActiveTheme, Theme},
};
use audio::AudioSettings;
use controls::ControlsSettings;
use general::GeneralSettings;
use interface::InterfaceSettings;
use playback::PlaybackSettings;
use privacy::PrivacySettings;
use video::VideoSettings;

const WINDOW_SIZE: Size<Pixels> = size(px(1048.), px(865.));
const HEADER_HEIGHT: Pixels = px(50.);

/// Opens the settings window. Each call opens a new window.
pub fn open_window(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            WINDOW_SIZE,
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some("Settings".into()),
            // Hides the native caption; the header draws its own.
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    };

    cx.open_window(options, |_, cx| cx.new(|_| SettingsWindow::default()))
        .expect("failed to open settings window");
}

#[derive(Clone, Copy, PartialEq)]
pub enum Category {
    General,
    Interface,
    Privacy,
    Controls,
    Playback,
    Video,
    Audio,
    Subtitles,
    Library,
    Network,
    Performance,
    Recording,
    Extensions,
}

pub struct SettingsWindow {
    category: Category,
    general: GeneralSettings,
    interface: InterfaceSettings,
    privacy: PrivacySettings,
    playback: PlaybackSettings,
    video: VideoSettings,
    audio: AudioSettings,
    controls: ControlsSettings,
}

impl Default for SettingsWindow {
    fn default() -> Self {
        Self {
            category: Category::General,
            general: GeneralSettings::default(),
            interface: InterfaceSettings::default(),
            privacy: PrivacySettings::default(),
            playback: PlaybackSettings::default(),
            video: VideoSettings::default(),
            audio: AudioSettings::default(),
            controls: ControlsSettings::default(),
        }
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let page = match self.category {
            Category::General => general::page(theme, &self.general, cx).into_any_element(),
            Category::Interface => interface::page(theme, &self.interface, cx).into_any_element(),
            Category::Privacy => privacy::page(theme, &self.privacy, cx).into_any_element(),
            Category::Playback => playback::page(theme, &self.playback, cx).into_any_element(),
            Category::Video => video::page(theme, &self.video, cx).into_any_element(),
            Category::Audio => audio::page(theme, &self.audio, cx).into_any_element(),
            Category::Controls => controls::page(theme, &self.controls, cx).into_any_element(),
            // Other categories are not built yet.
            _ => div().into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.sidebar_background)
            .text_color(theme.fg_primary)
            .child(header(theme, title(self.category)))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(nav::nav(theme, self.category, cx))
                    .child(
                        div()
                            .id("settings-page")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .px(px(24.))
                            .pt(px(20.))
                            .pb(px(100.))
                            .child(page),
                    ),
            )
    }
}

fn header(theme: &Theme, title: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .h(HEADER_HEIGHT)
        .pl(px(8.))
        .pr(px(14.))
        .bg(theme.settings_header)
        .window_control_area(WindowControlArea::Drag)
        .child(search_field(theme))
        .child(
            div()
                .flex_1()
                .px(px(32.))
                .text_size(px(16.))
                .text_color(theme.fg_primary)
                .child(title),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(32.))
                .h(px(32.))
                .rounded(px(4.))
                .window_control_area(WindowControlArea::Close)
                .hover(|style| style.bg(theme.hover))
                .child(icon("settings-close", px(24.), theme.fg_secondary)),
        )
}

fn title(category: Category) -> &'static str {
    match category {
        Category::Interface => "Interface Settings",
        Category::Privacy => "Privacy Settings",
        Category::Playback => "Playback Preferences",
        Category::Video => "Video Defaults",
        Category::Audio => "Audio Defaults",
        Category::Controls => "Mouse, Keyboard & Remote Controls",
        _ => "Global Settings",
    }
}

fn search_field(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w(px(200.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(6.))
        .bg(theme.settings_search)
        .child(icon("settings-search", px(24.), theme.fg_tertiary))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_disabled)
                .child("Search"),
        )
}
