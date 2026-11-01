//! The Global Settings window, from the `Settings - global` frame in the VLC
//! Redesign file. Only the General page is built so far.

mod audio;
mod controls;
mod extensions;
mod general;
mod interface;
mod library;
mod nav;
mod network;
mod performance;
mod playback;
mod privacy;
mod recording;
pub mod slider;
mod subtitles;
mod video;
pub mod widgets;

use gpui::{prelude::*, *};

use crate::{
    player::icon::icon,
    theme::{ActiveTheme, Theme},
};
use audio::AudioSettings;
use controls::ControlsSettings;
use extensions::ExtensionSettings;
use general::GeneralSettings;
use interface::InterfaceSettings;
use library::LibrarySettings;
use network::NetworkSettings;
use playback::PlaybackSettings;
use privacy::PrivacySettings;
use recording::RecordingSettings;
use subtitles::SubtitleSettings;
use video::VideoSettings;

const WINDOW_SIZE: Size<Pixels> = size(px(1048.), px(865.));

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

    cx.open_window(options, |_, cx| cx.new(SettingsWindow::new))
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

/// A text field on a settings page that can be typed into.
#[derive(Clone, Copy, PartialEq)]
pub enum Field {
    SnapshotPrefix,
    HttpProxy,
    NeverRemember,
}

impl Field {
    /// Whether `c` can be typed into this field. A snapshot name cannot hold the
    /// characters a file name cannot, and a proxy address cannot hold spaces.
    fn accepts(self, c: char) -> bool {
        if c.is_control() {
            return false;
        }
        match self {
            Field::SnapshotPrefix => !r#"\/:*?"<>|"#.contains(c),
            Field::HttpProxy => !c.is_whitespace(),
            Field::NeverRemember => true,
        }
    }
}

/// The field being typed into, and the text typed so far, as the pages see them.
pub struct Typing<'a> {
    pub field: Option<Field>,
    pub draft: &'a str,
}

/// A text field on a settings page that is edited in place. Clicking it starts
/// editing with the saved text. The typed text is shown with a caret until Enter
/// saves it or Escape drops it. When nothing is saved, `placeholder` is shown.
pub fn editable_field(
    theme: &Theme,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    field: Field,
    typing: &Typing,
    saved: String,
    placeholder: &'static str,
) -> impl IntoElement {
    let active = typing.field == Some(field);
    let text = if active {
        format!("{}|", typing.draft)
    } else if saved.is_empty() {
        placeholder.to_string()
    } else {
        saved.clone()
    };
    div()
        .id(id)
        .cursor_text()
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.draft = saved.clone();
            this.editing = Some(field);
            window.focus(&this.focus);
            cx.notify();
        }))
        .child(widgets::typed_field(theme, text, active))
}

pub struct SettingsWindow {
    /// Takes the typed text while a field is being edited.
    focus: FocusHandle,
    /// The field being edited, if any, and the text typed into it so far.
    editing: Option<Field>,
    draft: String,
    category: Category,
    general: GeneralSettings,
    interface: InterfaceSettings,
    privacy: PrivacySettings,
    playback: PlaybackSettings,
    video: VideoSettings,
    audio: AudioSettings,
    controls: ControlsSettings,
    subtitles: SubtitleSettings,
    library: LibrarySettings,
    network: NetworkSettings,
    recording: RecordingSettings,
    extensions: ExtensionSettings,
}

impl SettingsWindow {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            editing: None,
            draft: String::new(),
            category: Category::General,
            general: GeneralSettings::default(),
            interface: InterfaceSettings::default(),
            privacy: PrivacySettings::default(),
            playback: PlaybackSettings::default(),
            video: VideoSettings::default(),
            audio: AudioSettings::default(),
            controls: ControlsSettings::default(),
            subtitles: SubtitleSettings::default(),
            library: LibrarySettings::default(),
            network: NetworkSettings::default(),
            recording: RecordingSettings::default(),
            extensions: ExtensionSettings::default(),
        }
    }

    /// The field being typed into, and the text typed so far.
    fn typing(&self) -> Typing<'_> {
        Typing {
            field: self.editing,
            draft: &self.draft,
        }
    }

    /// Types into the field being edited. Enter saves it, Escape drops the change,
    /// and Backspace removes the last character.
    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.editing else {
            return;
        };
        match event.keystroke.key.as_str() {
            "enter" => {
                match field {
                    Field::SnapshotPrefix => crate::prefs::set_snapshot_prefix(&self.draft),
                    Field::NeverRemember => crate::prefs::set_never_remember(&self.draft),
                    Field::HttpProxy => {
                        let proxy = self.draft.clone();
                        crate::prefs::update(|saved| saved.options.http_proxy = proxy);
                        // The proxy is an option the engine starts with, so it restarts.
                        crate::engine::restart(cx);
                    }
                }
                self.editing = None;
            }
            "escape" => self.editing = None,
            "backspace" => {
                self.draft.pop();
            }
            _ => {
                if let Some(text) = event.keystroke.key_char.as_deref() {
                    self.draft
                        .extend(text.chars().filter(|c| field.accepts(*c)));
                }
            }
        }
        cx.notify();
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let page = match self.category {
            Category::General => general::page(theme, &self.general, cx).into_any_element(),
            Category::Interface => interface::page(theme, &self.interface, cx).into_any_element(),
            Category::Privacy => {
                privacy::page(theme, &self.privacy, &self.typing(), cx).into_any_element()
            }
            Category::Playback => playback::page(theme, &self.playback, cx).into_any_element(),
            Category::Video => {
                video::page(theme, &self.video, &self.typing(), cx).into_any_element()
            }
            Category::Audio => audio::page(theme, &self.audio, cx).into_any_element(),
            Category::Controls => controls::page(theme, &self.controls, cx).into_any_element(),
            Category::Subtitles => subtitles::page(theme, &self.subtitles, cx).into_any_element(),
            Category::Library => library::page(theme, &self.library, cx).into_any_element(),
            Category::Network => {
                network::page(theme, &self.network, &self.typing(), cx).into_any_element()
            }
            Category::Performance => performance::page(theme).into_any_element(),
            Category::Recording => recording::page(theme, &self.recording, cx).into_any_element(),
            Category::Extensions => {
                extensions::page(theme, &self.extensions, cx).into_any_element()
            }
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.sidebar_background)
            .text_color(theme.fg_primary)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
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
        .h(px(theme.sizes.settings_header_height))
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
                .id("settings-close")
                // Blocks the header's drag area under the button, so the click
                // closes the window instead of starting a drag.
                .occlude()
                .window_control_area(WindowControlArea::Close)
                .hover(|style| style.bg(theme.hover))
                .when(cfg!(not(target_os = "windows")), |close| {
                    close.on_click(|_, window, _| window.remove_window())
                })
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
        Category::Subtitles => "Subtitle Defaults",
        Category::Library => "Playlists, Folders & Files",
        Category::Network => "Network Connections & Security",
        Category::Performance => "Performance Settings",
        Category::Recording => "Recording, Casting & Streaming Out",
        Category::Extensions => "Add-ons & Scripts",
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

impl SettingsWindow {
    /// Asks for the folder snapshots are saved to, and saves the choice.
    pub fn choose_snapshot_folder(&mut self, cx: &mut Context<Self>) {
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
                    crate::prefs::set_snapshot_folder(folder);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::Field;

    #[test]
    fn a_snapshot_name_leaves_out_characters_a_file_name_cannot_hold() {
        assert!(Field::SnapshotPrefix.accepts('a'));
        assert!(Field::SnapshotPrefix.accepts(' '));
        for c in ['\\', '/', ':', '*', '?', '"', '<', '>', '|'] {
            assert!(!Field::SnapshotPrefix.accepts(c), "{c} should be refused");
        }
        assert!(!Field::SnapshotPrefix.accepts('\n'));
    }

    #[test]
    fn a_proxy_address_leaves_out_spaces() {
        assert!(Field::HttpProxy.accepts(':'));
        assert!(!Field::HttpProxy.accepts(' '));
    }
}
