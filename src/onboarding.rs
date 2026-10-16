//! The first-run setup, as shown in the design's "actual look" screens: a
//! welcome with the media folder, the theme and colour, and the basic
//! keyboard shortcuts. It is the only window on the first launch. Picking a
//! theme or colour restyles it at once, and Finish saves the choices, opens
//! the main window and closes this one.

use std::{
    path::PathBuf,
    sync::{Arc, LazyLock},
};

use gpui::{prelude::*, *};

use crate::{
    media,
    prefs::{self, Prefs},
    theme::{self, ActiveTheme, Theme},
    workspace::Workspace,
};

const STEPS: usize = 3;

static APP_ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Png,
        include_bytes!("../assets/icons/app-icon-256.png").to_vec(),
    ))
});

/// Opens the setup window. Called only on the first run, when no prefs are saved.
pub fn open(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1110.), px(780.)),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(concat!("Welcome to ", env!("APP_NAME")).into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    };

    cx.open_window(options, |_, cx| {
        let defaults = Prefs::default();
        cx.new(|_| OnboardingView {
            step: 0,
            theme_choice: defaults.theme,
            accent: defaults.accent,
            media_folder: defaults.media_folder,
        })
    })
    .expect("failed to open onboarding window");
}

pub struct OnboardingView {
    step: usize,
    /// 0 Light, 1 Dark, 2 System.
    theme_choice: usize,
    /// Index into the accent swatches.
    accent: usize,
    /// The folder whose videos fill the library.
    media_folder: PathBuf,
}

impl OnboardingView {
    /// Asks the user for a folder, and shows the one they pick.
    fn browse_media_folder(&mut self, cx: &mut Context<Self>) {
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
                    view.media_folder = folder;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}

impl Render for OnboardingView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.controls_background)
            .text_color(theme.fg_primary)
            .child(
                div()
                    .id("onboarding-page")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(48.))
                    .py(px(40.))
                    .child(page(theme, self, cx)),
            )
            .child(footer(theme, self, cx))
    }
}

/// The footer: on the theme step it holds the colour swatches, and on the
/// other steps a note. Back and Next (Finish on the last step) sit on the right.
fn footer(theme: &Theme, view: &OnboardingView, cx: &Context<OnboardingView>) -> impl IntoElement {
    let last = view.step + 1 == STEPS;

    let left = match view.step {
        1 => swatches(theme, view, cx).into_any_element(),
        2 => body_text(theme, "Find the full list in the menu.").into_any_element(),
        _ => div().into_any_element(),
    };

    let mut buttons = div().flex().items_center().gap(px(12.));
    if view.step > 0 {
        buttons = buttons.child(back_button(theme, cx));
    }
    buttons = buttons.child(next_button(theme, last, cx));

    div()
        .flex()
        .items_center()
        .justify_between()
        .min_h(px(72.))
        .px(px(48.))
        .py(px(16.))
        .bg(theme.controls_background)
        .child(left)
        .child(buttons)
}

fn back_button(theme: &Theme, cx: &Context<OnboardingView>) -> impl IntoElement {
    div()
        .id("onboarding-back")
        .flex()
        .items_center()
        .justify_center()
        .w(px(100.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.settings_option)
        .cursor_pointer()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.fg_secondary)
        .child("Back")
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.step = this.step.saturating_sub(1);
            cx.notify();
        }))
}

fn next_button(theme: &Theme, last: bool, cx: &Context<OnboardingView>) -> impl IntoElement {
    let label = if last { "Finish" } else { "Next" };

    div()
        .id("onboarding-next")
        .flex()
        .items_center()
        .justify_center()
        .w(px(100.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.accent)
        .cursor_pointer()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.accent_text)
        .child(label)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            if last {
                prefs::save(Prefs {
                    theme: this.theme_choice,
                    accent: this.accent,
                    media_folder: this.media_folder.clone(),
                    snapshot_folder: Prefs::default().snapshot_folder,
                    music_folder: Prefs::default().music_folder,
                    player_layout: Default::default(),
                });
                media::set_folder(cx, this.media_folder.clone());
                // Open the main window before closing this one, so the app
                // does not quit when the last window closes.
                Workspace::open_window(cx).expect("failed to open main window");
                window.remove_window();
            } else {
                this.step += 1;
                cx.notify();
            }
        }))
}

fn page(theme: &Theme, view: &OnboardingView, cx: &Context<OnboardingView>) -> AnyElement {
    match view.step {
        0 => welcome(theme, view, cx).into_any_element(),
        1 => theme_step(theme, view, cx).into_any_element(),
        _ => shortcuts_step(theme).into_any_element(),
    }
}

fn heading(theme: &Theme, text: &'static str) -> impl IntoElement {
    div()
        .text_size(px(24.))
        .font_weight(FontWeight::LIGHT)
        .text_color(theme.fg_bright)
        .child(text)
}

fn body_text(theme: &Theme, text: &'static str) -> impl IntoElement {
    div()
        .text_size(px(14.))
        .text_color(theme.fg_tertiary)
        .child(text)
}

/// The welcome, with the media folder chooser underneath it.
fn welcome(theme: &Theme, view: &OnboardingView, cx: &Context<OnboardingView>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(20.))
        .pt(px(48.))
        .child(img(APP_ICON.clone()).w(px(96.)).h(px(96.)))
        .child(heading(
            theme,
            concat!("Welcome to ", env!("APP_NAME"), "!"),
        ))
        .child(
            div()
                .max_w(px(600.))
                .text_center()
                .text_size(px(14.))
                .line_height(px(22.))
                .text_color(theme.fg_tertiary)
                .child(concat!(
                    env!("APP_NAME"),
                    " is a free and open source cross-platform multimedia player and \
                     framework that plays most multimedia files as well as DVDs, Audio CDs, \
                     VCDs, and various streaming protocols."
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .w(px(600.))
                .pt(px(32.))
                .child(body_text(
                    theme,
                    "Choose a Media Folder to get started with",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex_1()
                                .h(px(36.))
                                .px(px(12.))
                                .flex()
                                .items_center()
                                .rounded(px(6.))
                                .border_2()
                                .border_color(theme.rail_background)
                                .bg(theme.seek_track)
                                .text_sm()
                                .text_color(theme.fg_secondary)
                                .overflow_hidden()
                                .child(view.media_folder.display().to_string()),
                        )
                        .child(
                            div()
                                .id("onboarding-browse")
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(100.))
                                .h(px(36.))
                                .rounded(px(6.))
                                .bg(theme.settings_option)
                                .cursor_pointer()
                                .text_sm()
                                .text_color(theme.fg_tertiary)
                                .child("Browse")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.browse_media_folder(cx);
                                })),
                        ),
                ),
        )
}

/// The theme and colour step: a small player preview above the theme cards.
fn theme_step(
    theme: &Theme,
    view: &OnboardingView,
    cx: &Context<OnboardingView>,
) -> impl IntoElement {
    let mut cards = div().flex().gap(px(40.)).pt(px(24.));
    for (index, name) in ["Light", "Dark", "System"].into_iter().enumerate() {
        cards = cards.child(theme_card(
            theme,
            index,
            name,
            view.theme_choice == index,
            cx,
        ));
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(20.))
        .child(preview(theme))
        .child(heading(theme, "Select your preferred theme and color."))
        .child(cards)
}

/// A small picture of the player, so the theme choice shows what it changes.
fn preview(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .w(px(640.))
        .h(px(200.))
        .rounded(px(6.))
        .overflow_hidden()
        .bg(theme.video_background)
        .child(div().h(px(18.)).w_full().bg(theme.top_bar_background))
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(26.))
                .px(px(10.))
                .bg(theme.controls_background)
                .child(div().w(px(46.)).h(px(16.)).rounded(px(3.)).bg(theme.accent))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h(px(8.))
                        .rounded(px(3.))
                        .bg(theme.seek_track)
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .h_full()
                                .w(relative(0.2))
                                .rounded(px(3.))
                                .bg(theme.seek_played),
                        ),
                ),
        )
}

/// One theme card. The chosen one has an orange border.
fn theme_card(
    theme: &Theme,
    index: usize,
    name: &'static str,
    selected: bool,
    cx: &Context<OnboardingView>,
) -> impl IntoElement {
    let mut card = div()
        .id(name)
        .relative()
        .size(px(110.))
        .rounded(px(10.))
        .overflow_hidden()
        .cursor_pointer()
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.theme_choice = index;
            theme::apply(cx, this.theme_choice, this.accent);
            cx.notify();
        }));

    card = match index {
        0 => card.bg(rgb(0xb3b3b3)),
        1 => card.bg(rgb(0x222222)),
        _ => card
            .bg(rgb(0x222222))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .w(px(110.))
                    .h(px(110.))
                    .bg(rgb(0xb3b3b3)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(110.))
                    .h(px(110.))
                    .bg(rgb(0x222222))
                    .rounded(px(0.)),
            ),
    };

    if selected {
        card = card.border_2().border_color(theme.accent);
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .child(card)
        .child(body_text(theme, name))
}

/// The accent colour swatches, at the bottom left of the theme step. The
/// chosen one has a ring.
fn swatches(
    theme: &Theme,
    view: &OnboardingView,
    cx: &Context<OnboardingView>,
) -> impl IntoElement {
    let mut row = div().flex().items_center().gap(px(10.));
    for (index, color) in theme.accent_swatches.iter().enumerate() {
        let mut dot = div()
            .id(("swatch", index))
            .size(px(32.))
            .rounded_full()
            .bg(*color)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.accent = index;
                theme::apply(cx, this.theme_choice, this.accent);
                cx.notify();
            }));
        if index == view.accent {
            dot = dot.border_2().border_color(theme.accent);
        }
        row = row.child(dot);
    }
    row
}

fn shortcuts_step(theme: &Theme) -> impl IntoElement {
    // Each row holds two shortcuts, one on each side.
    let rows = [
        (
            ("Play / Pause", &["Space"][..]),
            ("Toggle Fullscreen", &["F"][..]),
        ),
        (
            ("Seek Backward / Forward", &["←", "→"][..]),
            ("Increase / Decrease Volume", &["↑", "↓"][..]),
        ),
        (
            ("Previous / Next Item", &["<", ">"][..]),
            ("Show / Hide Queue", &["Q"][..]),
        ),
        (
            ("Previous / Next Frame", &[",", "."][..]),
            ("Show / Hide File Browser", &["L"][..]),
        ),
        (
            ("Cycle Subtitle Track", &["V"][..]),
            ("Take a Snapshot", &["SHIFT", "S"][..]),
        ),
        (
            ("Cycle Audio Track", &["B"][..]),
            ("Record", &["SHIFT", "R"][..]),
        ),
    ];

    let mut table = div().flex().flex_col().gap(px(18.)).pt(px(24.));
    for ((left, left_keys), (right, right_keys)) in rows {
        table = table.child(
            div()
                .flex()
                .items_center()
                .gap(px(40.))
                .child(shortcut(theme, left, left_keys))
                .child(shortcut(theme, right, right_keys)),
        );
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .child(heading(theme, "Learn the basic keyboard shortcuts."))
        .child(table)
}

/// An action, and its keys in dark boxes. Keys written as a pair are
/// separated by a slash, except for modifier pairs such as SHIFT + S.
fn shortcut(theme: &Theme, action: &'static str, keys: &[&'static str]) -> impl IntoElement {
    let pair_with_slash = keys.len() == 2 && keys[0] != "SHIFT";

    let mut row = div().flex().flex_1().items_center().gap(px(10.)).child(
        div()
            .w(px(200.))
            .text_sm()
            .text_color(theme.fg_tertiary)
            .child(action),
    );

    for (index, key) in keys.iter().enumerate() {
        if index > 0 && pair_with_slash {
            row = row.child(div().text_color(theme.fg_disabled).child("/"));
        }
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(40.))
                .h(px(40.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(theme.settings_option)
                .text_sm()
                .text_color(theme.fg_secondary)
                .child(*key),
        );
    }
    row
}
