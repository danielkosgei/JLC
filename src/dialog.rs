//! Dialog windows opened from the player: adding subtitles, keyboard
//! shortcuts, opening a network stream, and creating a playlist.
//!
//! Built from exported PNGs. Fields and lists show the design's values, and
//! Save only does something once the dialogs are wired to playback.

use gpui::{prelude::*, *};

use crate::{
    player::icon::icon,
    playlists, streams,
    theme::{ActiveTheme, Theme},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Dialog {
    AddSubtitles,
    Keyboard,
    Network,
    Playlist,
    Customize,
}

impl Dialog {
    fn title(self) -> &'static str {
        match self {
            Dialog::AddSubtitles => "Add Subtitles",
            Dialog::Keyboard => "Keyboard Shortcuts",
            Dialog::Network => "Open Network Stream",
            Dialog::Playlist => "New Playlist",
            Dialog::Customize => "Customize Player",
        }
    }

    /// The window size, taken from the exported frames.
    fn size(self) -> Size<Pixels> {
        match self {
            Dialog::AddSubtitles | Dialog::Keyboard => size(px(1048.), px(800.)),
            Dialog::Network => size(px(1048.), px(631.)),
            Dialog::Playlist => size(px(713.), px(589.)),
            Dialog::Customize => size(px(1048.), px(760.)),
        }
    }

    /// Whether Save is enabled. The exports show it greyed out, except for
    /// Add Subtitles.
    fn saves(self) -> bool {
        matches!(self, Dialog::AddSubtitles)
    }
}

/// Opens the dialog in its own window.
pub fn open(cx: &mut App, dialog: Dialog) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            dialog.size(),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(dialog.title().into()),
            // Hides the native caption; the dialog draws its own header.
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    };

    let layout = crate::player::layout::current(cx);
    cx.open_window(options, move |window, cx| {
        let view = cx.new(|cx| DialogView {
            dialog,
            origin: 0,
            target: 1,
            open: None,
            text: String::new(),
            layout: layout.clone(),
            focus: cx.focus_handle(),
        });
        // The network dialog takes typing as soon as it opens.
        window.focus(&view.read(cx).focus.clone());
        view
    })
    .expect("failed to open dialog");
}

pub struct DialogView {
    dialog: Dialog,
    /// The chosen origin and target, as indexes into their option lists.
    origin: usize,
    target: usize,
    /// The dropdown whose list is open, if any.
    open: Option<Choice>,
    /// The text typed into the network or playlist dialog.
    text: String,
    /// The bottom bar layout being edited in the customize dialog.
    layout: crate::player::layout::Layout,
    /// Takes the typing in the network dialog.
    focus: FocusHandle,
}

/// The dropdowns on the Add Subtitles dialog.
#[derive(Clone, Copy, PartialEq)]
pub enum Choice {
    Origin,
    Target,
}

const ORIGINS: &[&str] = &["From Computer", "From OpenSubtitles", "From Link ..."];
const TARGETS: &[&str] = &["To This File", "To This Folder", "To This Playlist"];

impl DialogView {
    /// Types into the network dialog. Enter saves, and Escape closes the window.
    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Dialog::Network | Dialog::Playlist) {
            return;
        }
        let modifiers = event.keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform {
            return;
        }
        match event.keystroke.key.as_str() {
            "enter" => self.save(window, cx),
            "escape" => window.remove_window(),
            "backspace" => {
                self.text.pop();
                cx.notify();
            }
            _ => {
                if let Some(text) = event.keystroke.key_char.as_deref() {
                    self.text.push_str(text);
                    cx.notify();
                }
            }
        }
    }

    /// Asks for a subtitle file, loads it onto the current video, and closes the
    /// dialog. The origin and target choices are not used yet.
    fn add_subtitles(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let handle = window.window_handle();
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                if let Some(path) = paths.first() {
                    let loaded = cx.update(|cx| crate::engine::add_subtitle(cx, path));
                    if let Ok(Err(reason)) = loaded {
                        eprintln!("could not add subtitles: {reason}");
                    }
                }
                let _ = cx.update(|cx| handle.update(cx, |_, window, _| window.remove_window()));
            }
        })
        .detach();
    }

    /// Saves what was typed and closes the dialog. Only the network and playlist
    /// dialogs save, and only once something is typed.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.dialog, Dialog::Customize) {
            crate::player::layout::save(cx, self.layout.clone());
            window.remove_window();
            return;
        }
        if matches!(self.dialog, Dialog::AddSubtitles) {
            self.add_subtitles(window, cx);
            return;
        }
        let text = self.text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        match self.dialog {
            Dialog::Network => streams::add(cx, text),
            Dialog::Playlist => playlists::create(cx, text),
            _ => return,
        }
        window.remove_window();
    }
}

impl Render for DialogView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let dialog = self.dialog;

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.sidebar_background)
            .text_color(theme.fg_primary)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(header(theme, dialog.title()))
            .child(
                div()
                    .id("dialog-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(20.))
                    .py(px(22.))
                    .child(body(theme, dialog, self, cx)),
            )
            .child(footer(theme, dialog, self, cx))
    }
}

fn header(theme: &Theme, title: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(50.))
        .px(px(20.))
        .bg(theme.settings_header)
        .window_control_area(WindowControlArea::Drag)
        .child(div().text_sm().text_color(theme.fg_secondary).child(title))
        .child(
            div()
                .id("dialog-close")
                .cursor_pointer()
                .child(icon("settings-close", px(24.), theme.fg_secondary))
                .on_click(|_, window, _| window.remove_window()),
        )
}

fn footer(
    theme: &Theme,
    dialog: Dialog,
    view: &DialogView,
    cx: &Context<DialogView>,
) -> impl IntoElement {
    let saves = dialog.saves()
        || (matches!(dialog, Dialog::Network | Dialog::Playlist) && !view.text.trim().is_empty())
        || (matches!(dialog, Dialog::Customize)
            && view.layout != crate::player::layout::current(cx));
    let save_background = if saves {
        theme.seek_played
    } else {
        theme.settings_option
    };
    let save_text = if saves {
        theme.accent
    } else {
        theme.fg_disabled
    };

    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(72.))
        .px(px(20.))
        .bg(theme.settings_header)
        .child(
            div()
                .id("dialog-cancel")
                .flex()
                .items_center()
                .justify_center()
                .w(px(100.))
                .h(px(32.))
                .rounded(px(6.))
                .bg(theme.controls_background)
                .cursor_pointer()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.fg_secondary)
                .child("Cancel")
                .on_click(|_, window, _| window.remove_window()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(100.))
                .h(px(32.))
                .rounded(px(6.))
                .bg(save_background)
                .id("dialog-save")
                .cursor_pointer()
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.save(window, cx)))
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(save_text)
                .child("Save"),
        )
}

fn body(theme: &Theme, dialog: Dialog, view: &DialogView, cx: &Context<DialogView>) -> AnyElement {
    match dialog {
        Dialog::AddSubtitles => add_subtitles(theme, view, cx).into_any_element(),
        Dialog::Keyboard => keyboard(theme).into_any_element(),
        Dialog::Network => network(theme, view).into_any_element(),
        Dialog::Playlist => playlist(theme, view).into_any_element(),
        Dialog::Customize => customize(theme, view, cx).into_any_element(),
    }
}

/// A field that shows a value or a placeholder.
/// A text box that shows what was typed, or the placeholder while it is empty.
fn text_field(theme: &Theme, text: &str, placeholder: &'static str) -> impl IntoElement {
    div()
        .w_full()
        .h(px(40.))
        .px(px(12.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(if text.is_empty() {
            theme.fg_disabled
        } else {
            theme.fg_bright
        })
        .child(if text.is_empty() {
            placeholder.to_string()
        } else {
            text.to_string()
        })
}

fn field(theme: &Theme, text: &'static str, placeholder: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(36.))
        .px(px(12.))
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(if placeholder {
            theme.fg_disabled
        } else {
            theme.fg_secondary
        })
        .child(text)
}

/// A bold section heading with a line of help text under it.
fn section(theme: &Theme, title: &'static str, help: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .text_size(px(16.))
                .line_height(px(28.))
                .text_color(theme.fg_heading)
                .child(title),
        )
        .child(
            div()
                .text_sm()
                .line_height(px(24.5))
                .text_color(theme.fg_tertiary)
                .child(help),
        )
}

/// Like [`section`], with a dimmer note after the title, such as "(optional)".
fn section_note(
    theme: &Theme,
    title: &'static str,
    note: &'static str,
    help: &'static str,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .flex()
                .gap(px(5.))
                .text_size(px(16.))
                .line_height(px(28.))
                .child(div().text_color(theme.fg_heading).child(title))
                .child(div().text_color(theme.fg_tertiary).child(note)),
        )
        .child(
            div()
                .text_sm()
                .line_height(px(24.5))
                .text_color(theme.fg_tertiary)
                .child(help),
        )
}

fn add_subtitles(theme: &Theme, view: &DialogView, cx: &Context<DialogView>) -> impl IntoElement {
    const PAIRS: [(&str, &str); 15] = [
        ("The_Wand_S01E01.mp4", "The_Wand_S01E01.srt"),
        ("The_Wand_S01E02.mp4", "The_Wand_S01E02.srt"),
        ("The_Wand_S01E03.mp4", "The_Wand_S01E03.srt"),
        ("The_Wand_S01E04.mp4", "The_Wand_S01E04.srt"),
        ("The_Wand_S01E05.mp4", "The_Wand_S01E05.srt"),
        ("The_Wand_S01E06.mp4", "The_Wand_S01E06.srt"),
        ("The_Wand_S01E07.mp4", "The_Wand_S01E07.srt"),
        ("The_Wand_S01E08.mp4", "The_Wand_S01E08.srt"),
        ("The_Wand_S01E09.mp4", "The_Wand_S01E09.srt"),
        ("The_Wand_S01E10.mp4", "The_Wand_S01E10.srt"),
        ("The_Wand_S01E11.mp4", "The_Wand_S01E11.srt"),
        ("The_Wand_S01E12.mp4", "The_Wand_S01E12.srt"),
        ("The_Wand_S01E13.mp4", "The_Wand_S01E13.srt"),
        ("The_Wand_S01E14.mp4", "The_Wand_S01E14.srt"),
        ("The_Wand_S01E15.mp4", "The_Wand_S01E15.srt"),
    ];

    let mut column = div().flex().flex_col().gap(px(14.));

    // The scope, source, and folder the subtitles are added to.
    column = column.child(
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(choice_field(
                theme,
                Choice::Target,
                TARGETS,
                view.target,
                view.open,
                cx,
            ))
            .child(choice_field(
                theme,
                Choice::Origin,
                ORIGINS,
                view.origin,
                view.open,
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(34.))
                    .px(px(12.))
                    .rounded(px(6.))
                    .bg(theme.settings_option)
                    .text_sm()
                    .text_color(theme.fg_secondary)
                    .child(icon("folder", px(20.), theme.fg_secondary))
                    .child("Videos / Shows / The Wand / S01"),
            ),
    );

    for (video, subtitle) in PAIRS {
        column = column.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .h(px(26.))
                .pl(px(8.))
                .child(file_name(theme, "videos", video, px(245.)))
                .child(
                    div()
                        .w(px(284.))
                        .text_sm()
                        .text_color(theme.fg_disabled)
                        .overflow_hidden()
                        .child("- - - - - - - - - - - - - - - - - - - - - - - - - - - -"),
                )
                .child(file_name(theme, "subtitle-file", subtitle, px(245.))),
        );
    }
    column
}

/// A file's icon and name, in a block of fixed width.
fn file_name(
    theme: &Theme,
    icon_name: &'static str,
    name: &'static str,
    width: Pixels,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w(width)
        .text_sm()
        .text_color(theme.fg_tertiary)
        .child(icon(icon_name, px(20.), theme.fg_tertiary))
        .child(name)
}

/// A dropdown with its option list. Picking an option sets it and closes the list.
fn choice_field(
    theme: &Theme,
    which: Choice,
    options: &'static [&'static str],
    selected: usize,
    open: Option<Choice>,
    cx: &Context<DialogView>,
) -> impl IntoElement {
    let trigger = div()
        .id(match which {
            Choice::Origin => "choice-origin",
            Choice::Target => "choice-target",
        })
        .flex()
        .items_center()
        .justify_between()
        .w(px(200.))
        .h(px(34.))
        .px(px(12.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .cursor_pointer()
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(options[selected])
        .child(icon("settings-chevron-down", px(16.), theme.fg_secondary))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.open = if this.open == Some(which) {
                None
            } else {
                Some(which)
            };
            cx.notify();
        }));

    let mut column = div().relative().w(px(200.)).child(trigger);
    if open == Some(which) {
        let mut list = div()
            .absolute()
            .top(px(40.))
            .left_0()
            .w(px(200.))
            .flex()
            .flex_col()
            .p(px(4.))
            .rounded(px(6.))
            .bg(theme.settings_option);

        for (index, option) in options.iter().enumerate() {
            let mut row = div()
                .id(*option)
                .flex()
                .items_center()
                .justify_between()
                .h(px(36.))
                .px(px(12.))
                .rounded(px(4.))
                .cursor_pointer()
                .text_sm()
                .text_color(theme.fg_secondary)
                .hover(|style| style.bg(theme.settings_nav_selected))
                .child(*option)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    match which {
                        Choice::Origin => this.origin = index,
                        Choice::Target => this.target = index,
                    }
                    this.open = None;
                    cx.notify();
                }));
            if index == selected {
                row =
                    row.bg(theme.settings_nav_selected)
                        .child(icon("check", px(16.), theme.accent));
            }
            list = list.child(row);
        }
        column = column.child(list);
    }
    column
}

fn keyboard(theme: &Theme) -> impl IntoElement {
    // Each row: an action, its hotkey, and an empty global hotkey.
    let basic = [
        ("Toggle fullscreen", "F"),
        ("Exit fullscreen / close dialog", "esc"),
        ("Show playback position and time", "T"),
        ("Show interface controls in fullscreen", "I"),
    ];
    let playback = [
        ("Play / pause", "Space"),
        ("Stop playback", "S"),
        ("Next track", "N"),
        ("Previous track", "P"),
        ("Next program / Service ID", "X"),
    ];

    let key = |label: &'static str, hotkey: &'static str| {
        div()
            .flex()
            .items_center()
            .gap(px(90.))
            .h(px(48.))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(theme.fg_primary)
                    .child(label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w(px(270.))
                    .h(px(36.))
                    .px(px(12.))
                    .rounded(px(4.))
                    .bg(theme.seek_track)
                    .text_sm()
                    .text_color(theme.fg_secondary)
                    .child(div().flex_1().text_center().child(hotkey))
                    .child(icon("edit", px(14.), theme.fg_tertiary)),
            )
            .child(
                div()
                    .w(px(270.))
                    .h(px(36.))
                    .rounded(px(4.))
                    .bg(theme.seek_track),
            )
    };

    let mut column = div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(40.))
                .child(
                    div()
                        .flex_1()
                        .h(px(34.))
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .rounded(px(6.))
                        .bg(theme.settings_search)
                        .text_sm()
                        .text_color(theme.fg_disabled)
                        .child(icon("settings-search", px(24.), theme.fg_tertiary))
                        .child("Search Keyboard Shortcuts..."),
                )
                .child(
                    div()
                        .w(px(200.))
                        .h(px(34.))
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .rounded(px(6.))
                        .bg(theme.settings_option)
                        .text_sm()
                        .text_color(theme.fg_secondary)
                        .child("All Fields")
                        .child(icon("settings-chevron-down", px(16.), theme.fg_secondary)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(90.))
                .h(px(44.))
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(div().flex_1().child("Action"))
                .child(div().w(px(270.)).text_center().child("Hotkey"))
                .child(div().w(px(270.)).text_center().child("Global Hotkey")),
        );

    column = column.child(section_heading(theme, "Basic"));
    for (label, hotkey) in basic {
        column = column.child(key(label, hotkey));
    }
    column = column
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(section_heading(theme, "Playback"));
    for (label, hotkey) in playback {
        column = column.child(key(label, hotkey));
    }
    column
}

fn section_heading(theme: &Theme, title: &'static str) -> impl IntoElement {
    div()
        .py(px(14.))
        .text_size(px(16.))
        .text_color(theme.fg_tertiary)
        .child(title)
}

fn network(theme: &Theme, view: &DialogView) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(section(
            theme,
            "Network URL",
            "You can enter multiple links to load.",
        ))
        .child(
            div()
                .w_full()
                .h(px(194.))
                .pl(px(12.))
                .pr(px(18.))
                .py(px(8.))
                .rounded(px(6.))
                .border_2()
                .border_color(theme.rail_background)
                .bg(theme.seek_track)
                .text_sm()
                .text_color(if view.text.is_empty() {
                    theme.fg_disabled
                } else {
                    theme.fg_bright
                })
                .child(if view.text.is_empty() {
                    "e.g., https://www.example.com/stream.avi".to_string()
                } else {
                    view.text.clone()
                }),
        )
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(section_note(
            theme,
            "Playlist Name",
            "(optional)",
            "The playlist will be saved and displayed with this title.",
        ))
        .child(field(theme, "e.g., Favorite TV Channels", true))
}

fn playlist(theme: &Theme, view: &DialogView) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap(px(20.))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(20.))
                        .child(section(
                            theme,
                            "Playlist Details",
                            "The playlist will be saved and displayed with this title and thumbnail.",
                        ))
                        .child(text_field(theme, &view.text, "e.g., Favorite Videos")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(112.))
                        .rounded(px(6.))
                        .border_2()
                        .border_color(theme.rail_background)
                        .bg(theme.seek_track)
                        .child(plus_button(theme, px(3.))),
                ),
        )
        .child(div().h(px(1.)).w_full().bg(theme.divider))
        .child(section(
            theme,
            "Select Files",
            "These files will be added to the playlist.",
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .h(px(186.))
                .rounded(px(6.))
                .border_2()
                .border_dashed()
                .border_color(rgb(0x2d2d2d))
                .bg(theme.seek_track)
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_disabled)
                        .child("Drag files into the box or click here to select files."),
                )
                .child(plus_button(theme, px(30.))),
        )
}

/// The dark plus button of the playlist dialog. `across` is its side padding.
fn plus_button(theme: &Theme, across: Pixels) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .px(across)
        .py(px(3.))
        .rounded(px(5.))
        .bg(rgb(0x161616))
        .child(icon("plus", px(24.), theme.fg_secondary))
}

/// The preview that follows the pointer while a control is dragged.
struct DragPreview(String);

impl Render for DragPreview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(theme.settings_option)
            .text_sm()
            .text_color(theme.fg_bright)
            .child(self.0.clone())
    }
}

/// The customize dialog: the palette of controls, and the two strips of the
/// bottom bar. Drag a control onto a strip to place it. Drag one off a strip,
/// or onto the palette, to remove it. Controls whose feature is not built yet
/// are greyed out and cannot be dragged.
fn customize(theme: &Theme, view: &DialogView, cx: &Context<DialogView>) -> impl IntoElement {
    use crate::player::layout::{Control, PALETTE};

    let entity = cx.entity();

    let mut palette = div()
        .id("customize-palette")
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .w_full()
        .on_drop({
            let entity = entity.clone();
            move |control: &Control, _window: &mut Window, cx: &mut App| {
                entity.update(cx, |view, cx| {
                    view.layout.remove(*control);
                    cx.notify();
                });
            }
        });

    for entry in PALETTE {
        let color = if entry.control.is_some() {
            theme.fg_secondary
        } else {
            theme.fg_disabled
        };
        let mut tile = div()
            .id(entry.label)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .w(px(96.))
            .py(px(8.))
            .text_size(px(11.))
            .text_color(color)
            .child(if entry.icon.is_empty() {
                div().h(px(24.)).into_any_element()
            } else {
                icon(entry.icon, px(24.), color).into_any_element()
            })
            .child(entry.label);
        if let Some(control) = entry.control {
            let label = entry.label;
            tile = tile
                .cursor_pointer()
                .on_drag(control, move |_: &Control, _, _, cx| {
                    cx.new(|_| DragPreview(label.to_string()))
                });
        }
        palette = palette.child(tile);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .w_full()
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child(
                    "Drag a control onto a strip of the bottom bar to place it. Drag it off the \n                     strip, or back onto the controls, to remove it.",
                ),
        )
        .child(palette)
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child("Bottom bar, left of the play buttons"),
        )
        .child(bar_strip(
            theme,
            &entity,
            "strip-left",
            &view.layout.left,
            false,
        ))
        .child(
            div()
                .text_sm()
                .text_color(theme.fg_tertiary)
                .child("Bottom bar, right of the volume"),
        )
        .child(bar_strip(
            theme,
            &entity,
            "strip-right",
            &view.layout.right,
            true,
        ))
}

/// One strip of the bottom bar in the customize dialog. Dropping a control on it
/// places the control at its end. `right` picks the strip the control lands in.
fn bar_strip(
    theme: &Theme,
    entity: &Entity<DialogView>,
    id: &'static str,
    controls: &[crate::player::layout::Control],
    right: bool,
) -> impl IntoElement {
    use crate::player::layout::{Control, label_of};

    let drop_entity = entity.clone();
    let mut strip = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.))
        .min_h(px(56.))
        .px(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .on_drop(
            move |control: &Control, _window: &mut Window, cx: &mut App| {
                drop_entity.update(cx, |view, cx| {
                    view.layout.place(*control, right);
                    cx.notify();
                });
            },
        );

    for (index, control) in controls.iter().enumerate() {
        let label = label_of(*control);
        strip = strip.child(
            div()
                .id((id, index))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(4.))
                .bg(theme.settings_option)
                .cursor_pointer()
                .text_sm()
                .text_color(theme.fg_secondary)
                .on_drag(*control, move |_: &Control, _, _, cx| {
                    cx.new(|_| DragPreview(label.to_string()))
                })
                .child(label),
        );
    }
    strip
}
