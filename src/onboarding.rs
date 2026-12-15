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
    player::icon::icon,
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
            size(px(1090.), px(759.)),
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
    .detach_and_log_err(cx);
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

        // The design places everything at fixed positions in the window.
        let mut page = div()
            .relative()
            .size_full()
            .bg(window_background(theme))
            .text_color(theme.fg_primary)
            .child(match self.step {
                0 => welcome(theme, self, cx).into_any_element(),
                1 => theme_step(theme, self, cx).into_any_element(),
                _ => shortcuts_step(theme).into_any_element(),
            });

        if self.step > 0 {
            page = page.child(back_button(theme, cx));
        }
        page.child(next_button(theme, self.step + 1 == STEPS, cx))
    }
}

/// The window's own background, which is the sidebar colour without its
/// transparency.
fn window_background(theme: &Theme) -> Hsla {
    Hsla {
        a: 1.0,
        ..theme.sidebar_background
    }
}

fn back_button(theme: &Theme, cx: &Context<OnboardingView>) -> impl IntoElement {
    div()
        .id("onboarding-back")
        .absolute()
        .bottom(px(56.))
        .right(px(170.))
        .flex()
        .items_center()
        .justify_center()
        .w(px(100.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.controls_background)
        .cursor_pointer()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.fg_tertiary)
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
        .absolute()
        .bottom(px(56.))
        .right(px(62.))
        .flex()
        .items_center()
        .justify_center()
        .w(px(100.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(theme.accent)
        .cursor_pointer()
        .text_size(px(16.))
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
                    resize_to_video: true,
                    ..Prefs::default()
                });
                media::set_folder(cx, this.media_folder.clone());
                // Close this window only after the main window has opened, so the
                // app does not quit when the last window closes.
                let main_window = Workspace::open_window(cx);
                let this_window = window.window_handle();
                cx.spawn(async move |_, cx| {
                    if let Err(reason) = main_window.await {
                        crate::logfile::error(format_args!(
                            "{}: failed to open main window: {reason}",
                            crate::APP_NAME
                        ));
                        return;
                    }
                    cx.update(|cx| {
                        let _ = this_window.update(cx, |_, window, _| window.remove_window());
                    });
                })
                .detach();
            } else {
                this.step += 1;
                cx.notify();
            }
        }))
}

/// The welcome, with the media folder chooser underneath it.
fn welcome(theme: &Theme, view: &OnboardingView, cx: &Context<OnboardingView>) -> impl IntoElement {
    div()
        .size_full()
        .child(
            div()
                .absolute()
                .top(px(116.))
                .w_full()
                .flex()
                .justify_center()
                .child(img(APP_ICON.clone()).size(px(141.))),
        )
        .child(
            div()
                .absolute()
                .top(px(286.))
                .w_full()
                .text_center()
                .text_size(px(32.))
                .font_weight(FontWeight::LIGHT)
                .text_color(theme.fg_bright)
                .child(concat!("Welcome to ", env!("APP_NAME"), "!")),
        )
        .child(
            div()
                .absolute()
                .top(px(362.))
                .left(px(248.))
                .w(px(595.))
                .text_size(px(16.))
                .line_height(px(28.))
                .font_weight(FontWeight::LIGHT)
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
                .absolute()
                .top(px(500.))
                .left(px(248.))
                .w(px(595.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(theme.fg_secondary)
                        .child("Choose a Media Folder to get started with"),
                )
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
                                .text_size(px(16.))
                                .text_color(theme.fg_primary)
                                .overflow_hidden()
                                .child(view.media_folder.display().to_string()),
                        )
                        .child(
                            div()
                                .id("onboarding-browse")
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(114.))
                                .h(px(36.))
                                .rounded(px(6.))
                                .bg(theme.controls_background)
                                .cursor_pointer()
                                .text_size(px(16.))
                                .text_color(theme.fg_secondary)
                                .child("Browse")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.browse_media_folder(cx);
                                })),
                        ),
                ),
        )
}

/// The theme and colour step: a small player, the heading over it, the theme
/// cards, and the colour swatches along the bottom.
fn theme_step(
    theme: &Theme,
    view: &OnboardingView,
    cx: &Context<OnboardingView>,
) -> impl IntoElement {
    let mut step = div().size_full().child(preview(theme)).child(
        div()
            .absolute()
            .top(px(173.))
            .w_full()
            .text_center()
            .text_size(px(24.))
            .line_height(px(42.))
            .font_weight(FontWeight::LIGHT)
            .text_color(theme.fg_tertiary)
            .child("Select your preferred theme and color."),
    );

    for (index, name) in ["Light", "Dark", "System"].into_iter().enumerate() {
        step = step.child(theme_card(
            theme,
            index,
            name,
            view.theme_choice == index,
            cx,
        ));
    }

    let mut swatches = div()
        .absolute()
        .top(px(655.))
        .left(px(41.))
        .flex()
        .gap(px(16.));
    for (index, color) in theme.accent_swatches.iter().enumerate() {
        let dot = div()
            .id(("swatch", index))
            .flex()
            .items_center()
            .justify_center()
            .size(px(64.))
            .rounded_full()
            .border_4()
            .border_color(if index == view.accent {
                theme.accent_dim
            } else {
                gpui::transparent_black()
            })
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.accent = index;
                theme::apply(cx, this.theme_choice, this.accent);
                cx.notify();
            }))
            .child(div().size(px(42.)).rounded_full().bg(*color));
        swatches = swatches.child(dot);
    }
    step.child(swatches)
}

/// The player at 55% size, so the theme choice shows what it changes.
fn preview(theme: &Theme) -> impl IntoElement {
    let dim = theme.fg_tertiary;

    let mut window_buttons = div().flex().items_center();
    for name in [
        "win-minimize",
        "win-maximize",
        "win-fullscreen",
        "win-close",
    ] {
        window_buttons = window_buttons.child(div().px(px(3.3)).child(icon(name, px(13.2), dim)));
    }

    let mut extras = div().flex().items_center().gap(px(11.));
    for name in ["ctl-audio", "ctl-subtitles", "ctl-settings", "ctl-queue"] {
        extras = extras.child(icon(name, px(13.2), dim));
    }

    let time = |text: &'static str| {
        div()
            .text_size(px(7.7))
            .text_color(theme.fg_tertiary)
            .child(text)
    };

    div()
        .absolute()
        .top(px(19.))
        .left(px(17.))
        .w(px(1056.))
        .h(px(594.))
        .flex()
        .flex_col()
        .justify_between()
        .bg(theme.video_background)
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(22.))
                .px(px(3.3))
                .bg(theme.top_bar_background)
                .child(img(APP_ICON.clone()).size(px(13.2)))
                .child(window_buttons),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.))
                .h(px(29.7))
                .px(px(11.))
                .bg(theme.controls_background)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.4))
                        .child(icon("prev", px(13.2), dim))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(29.7))
                                .h(px(17.))
                                .rounded(px(3.))
                                .bg(theme.accent)
                                .child(icon("play", px(13.2), theme.accent_text)),
                        )
                        .child(icon("next", px(13.2), dim)),
                )
                .child(time("00:02:10"))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h(px(14.))
                        .rounded(px(3.))
                        .bg(theme.seek_track)
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .h_full()
                                .w(relative(0.08))
                                .rounded(px(3.))
                                .bg(theme.seek_played),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(relative(0.08))
                                .h_full()
                                .w(px(3.))
                                .bg(theme.accent),
                        ),
                )
                .child(time("00:25:40"))
                .child(icon("volume", px(13.2), dim))
                .child(
                    div()
                        .w(px(36.))
                        .h(px(9.))
                        .rounded(px(2.))
                        .bg(theme.seek_track),
                )
                .child(extras),
        )
}

/// One theme card, with its name under it. The chosen one has an accent border.
fn theme_card(
    theme: &Theme,
    index: usize,
    name: &'static str,
    selected: bool,
    cx: &Context<OnboardingView>,
) -> impl IntoElement {
    let face = div().size(px(100.)).rounded(px(12.));
    let face = match index {
        0 => face.bg(rgb(0xafafaf)),
        1 => face.bg(rgb(0x222222)),
        // Dark on the left, light on the right, split on the diagonal.
        _ => face.bg(linear_gradient(
            238.7,
            linear_color_stop(rgb(0xafafaf), 0.52411),
            linear_color_stop(rgb(0x222222), 0.52411),
        )),
    };

    div()
        .id(name)
        .absolute()
        .top(px(286.))
        .left(px(327. + 156. * index as f32))
        .w(px(124.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(18.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.theme_choice = index;
            theme::apply(cx, this.theme_choice, this.accent);
            cx.notify();
        }))
        .child(
            div()
                .p(px(8.))
                .rounded(px(19.))
                .border_4()
                .border_color(if selected {
                    theme.accent
                } else {
                    gpui::transparent_black()
                })
                .child(face),
        )
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::LIGHT)
                .text_color(theme.fg_secondary)
                .child(name),
        )
}

fn shortcuts_step(theme: &Theme) -> impl IntoElement {
    // Each side holds six shortcuts, as an action and its keys.
    let left = [
        ("Play / Pause", &["Space"][..]),
        ("Seek Backward / Forward", &["←", "→"][..]),
        ("Previous / Next Item", &["<", ">"][..]),
        ("Previous / Next Frame", &[",", "."][..]),
        ("Cycle Subtitle Track", &["V"][..]),
        ("Cycle Audio Track", &["B"][..]),
    ];
    let right = [
        ("Toggle Fullscreen", &["F"][..]),
        ("Increase / Decrease Volume", &["↑", "↓"][..]),
        ("Show / Hide Queue", &["Q"][..]),
        ("Show / Hide File Browser", &["L"][..]),
        ("Take a Snapshot", &["SHIFT", "S"][..]),
        ("Record", &["SHIFT", "R"][..]),
    ];

    div()
        .size_full()
        .child(
            div()
                .absolute()
                .top(px(60.))
                .w_full()
                .text_center()
                .text_size(px(24.))
                .line_height(px(42.))
                .text_color(theme.fg_tertiary)
                .child("Learn the basic keyboard shortcuts."),
        )
        .child(
            div()
                .absolute()
                .top(px(154.))
                .left(px(62.))
                .flex()
                .items_center()
                .gap(px(150.))
                .child(shortcut_column(theme, &left))
                .child(shortcut_column(theme, &right)),
        )
        .child(
            div()
                .absolute()
                .bottom(px(56.))
                .left(px(62.))
                .h(px(32.))
                .flex()
                .items_center()
                .text_size(px(16.))
                .text_color(theme.fg_disabled)
                .child("Find the full list in the menu."),
        )
}

/// A column of actions, and next to it the keys that run them.
fn shortcut_column(theme: &Theme, rows: &[(&'static str, &[&'static str])]) -> impl IntoElement {
    let mut actions = div().flex().flex_col().gap(px(40.)).w(px(220.));
    let mut keys = div().flex().flex_col().gap(px(40.)).w(px(153.));
    for (action, row) in rows {
        actions = actions.child(
            div()
                .flex()
                .items_center()
                .h(px(42.))
                .text_size(px(16.))
                .line_height(px(28.))
                .font_weight(FontWeight::LIGHT)
                .text_color(theme.fg_tertiary)
                .child(*action),
        );
        keys = keys.child(key_row(theme, row));
    }
    div()
        .flex()
        .items_start()
        .gap(px(20.))
        .child(actions)
        .child(keys)
}

/// The keys of one shortcut. A pair is separated by a slash, except for a
/// modifier and its key, which sit together.
fn key_row(theme: &Theme, keys: &[&'static str]) -> impl IntoElement {
    let modifier = keys.first() == Some(&"SHIFT");
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(if modifier { 4. } else { 10. }));
    for (index, key) in keys.iter().enumerate() {
        if index > 0 && !modifier {
            row = row.child(
                div()
                    .text_size(px(16.))
                    .line_height(px(28.))
                    .text_color(theme.fg_tertiary)
                    .child("/"),
            );
        }
        // The keys of a slash pair are narrow. Others get wider caps.
        let wide = modifier || keys.len() == 1;
        row = row.child(key_cap(theme, key, wide));
    }
    row
}

fn key_cap(theme: &Theme, key: &'static str, wide: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(42.))
        .px(px(if wide { 20. } else { 12. }))
        .rounded(px(12.))
        .border_3()
        .border_color(theme.border)
        .bg(theme.controls_background)
        .shadow(vec![BoxShadow {
            color: rgba(0x5c5c5c40).into(),
            offset: point(px(0.), px(6.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: false,
        }])
        .text_size(px(16.))
        .line_height(px(28.))
        .font_weight(FontWeight::LIGHT)
        .text_color(theme.fg_bright)
        .child(key)
}
