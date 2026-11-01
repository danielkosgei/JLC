//! The Video page of the settings window.

use gpui::{prelude::*, *};

use super::{
    Field, SettingsWindow, general::advanced_options, subtitles::option_cycle, widgets::*,
};
use crate::{prefs, theme::Theme};

const DEINTERLACE: &[&str] = &["Automatic", "On", "Off"];
const DEINTERLACE_METHODS: &[&str] = &[
    "Automatic",
    "Blend",
    "Bob",
    "Discard",
    "Linear",
    "Yadif",
    "Yadif (2x)",
];
const ASPECT_RATIOS: &[&str] = &["Automatic", "4:3", "16:9", "16:10", "1:1", "21:9"];
const CROPS: &[&str] = &["None", "4:3", "16:9", "16:10", "1:1", "21:9"];
const SNAPSHOT_FORMATS: &[&str] = &["PNG", "JPEG"];

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`VideoSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    EnableVideo,
    Wallpaper,
    ScaleToWindow,
}

pub struct VideoSettings {
    switches: [bool; 3],
}

impl VideoSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            switches: [
                true,  // EnableVideo
                false, // Wallpaper
                true,  // ScaleToWindow
            ],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &VideoSettings,
    editing: Option<Field>,
    draft: &str,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(output(theme, settings, cx))
        .child(picture(theme, cx))
        .child(deinterlacing(theme))
        .child(framing(theme, settings, cx))
        .child(snapshots(theme, editing, draft, cx))
        .child(advanced_options(theme))
}

/// A toggle wired to flip `which` on the settings window.
fn switch(
    theme: &Theme,
    settings: &VideoSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.video.flip(which);
            cx.notify();
        }),
    )
}

fn output(
    theme: &Theme,
    settings: &VideoSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Output")
        .child(row_with_info(
            theme,
            "Enable video",
            switch(
                theme,
                settings,
                cx,
                "switch-enable-video",
                Switch::EnableVideo,
            ),
        ))
        .child(row_with_info(
            theme,
            "Start videos in fullscreen",
            toggle(
                theme,
                "switch-start-fullscreen",
                prefs::start_fullscreen(),
                |_, window, _| {
                    prefs::set_start_fullscreen(!prefs::start_fullscreen());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Stop the screensaver during playback",
            toggle(
                theme,
                "switch-stop-screensaver",
                prefs::stop_screensaver(),
                |_, window, _| {
                    prefs::set_stop_screensaver(!prefs::stop_screensaver());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Play video as desktop wallpaper",
            switch(theme, settings, cx, "switch-wallpaper", Switch::Wallpaper),
        ))
}

/// The picture sliders and the reset button. Labels sit to the left of each
/// slider, with no info icons.
fn picture(theme: &Theme, cx: &Context<SettingsWindow>) -> impl IntoElement {
    let mut picture = section(theme, "Picture");
    for (index, label) in ["Hue", "Brightness", "Contrast", "Saturation", "Gamma"]
        .into_iter()
        .enumerate()
    {
        picture = picture.child(row(
            theme,
            label,
            div()
                .flex()
                .items_center()
                .w(px(320.))
                .h(px(32.))
                .child(crate::player::effects::adjust_bar(theme, cx, index, true)),
        ));
    }
    picture.child(row(
        theme,
        "Reset picture",
        div()
            .id("reset-picture")
            .cursor_pointer()
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                crate::engine::reset_adjustments(cx);
                cx.notify();
            }))
            .child(action_button(theme, "Reset")),
    ))
}

/// Deinterlacing choices. They are instance options, so a change restarts the
/// engine.
fn deinterlacing(theme: &Theme) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    section(theme, "Deinterlacing")
        .child(row_with_info(
            theme,
            "Deinterlacing",
            option_cycle(
                theme,
                DEINTERLACE,
                &options.deinterlace,
                |options, value| options.deinterlace = value.to_string(),
            ),
        ))
        .child(row_with_info(
            theme,
            "Method",
            option_cycle(
                theme,
                DEINTERLACE_METHODS,
                &options.deinterlace_method,
                |options, value| options.deinterlace_method = value.to_string(),
            ),
        ))
}

fn framing(
    theme: &Theme,
    settings: &VideoSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    let options = prefs::load().unwrap_or_default().options;
    section(theme, "Framing")
        .child(row_with_info(
            theme,
            "Aspect ratio",
            option_cycle(
                theme,
                ASPECT_RATIOS,
                &options.aspect_ratio,
                |options, value| options.aspect_ratio = value.to_string(),
            ),
        ))
        .child(row_with_info(
            theme,
            "Crop",
            option_cycle(theme, CROPS, &options.crop, |options, value| {
                options.crop = value.to_string()
            }),
        ))
        .child(row_with_info(
            theme,
            "Scale video to the window",
            switch(
                theme,
                settings,
                cx,
                "switch-scale-to-window",
                Switch::ScaleToWindow,
            ),
        ))
        .child(row_with_info(theme, "Zoom", dropdown(theme, "Fit")))
        .child(row_with_info(
            theme,
            "Position in the window",
            dropdown(theme, "Center"),
        ))
}

/// The folder a snapshot is saved to, shown in a field.
fn folder_field(theme: &Theme, folder: &std::path::Path) -> impl IntoElement {
    div()
        .w(px(210.))
        .h(px(36.))
        .px(px(12.))
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(px(6.))
        .border_2()
        .border_color(theme.rail_background)
        .bg(theme.seek_track)
        .text_sm()
        .text_color(theme.fg_secondary)
        .child(folder.display().to_string())
}

/// The image format snapshots are saved in. Saved straight away, and the next
/// snapshot uses it.
fn snapshot_format(theme: &Theme) -> impl IntoElement {
    let current = prefs::load().unwrap_or_default().snapshot_format;
    let index = SNAPSHOT_FORMATS
        .iter()
        .position(|format| *format == current)
        .unwrap_or(0);
    stepper(
        theme,
        SNAPSHOT_FORMATS[index].to_string(),
        move |step, window, _| {
            let next = (index as i32 + step).clamp(0, SNAPSHOT_FORMATS.len() as i32 - 1) as usize;
            prefs::set_snapshot_format(SNAPSHOT_FORMATS[next]);
            window.refresh();
        },
    )
}

/// The snapshot file name prefix. Clicking it starts editing, and the text typed
/// is shown with a caret until Enter or Escape.
fn prefix_field(
    theme: &Theme,
    editing: Option<Field>,
    draft: &str,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    let active = editing == Some(Field::SnapshotPrefix);
    let text = if active {
        format!("{draft}|")
    } else {
        prefs::snapshot_prefix()
    };
    div()
        .id("snapshot-prefix")
        .cursor_text()
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.draft = prefs::snapshot_prefix();
            this.editing = Some(Field::SnapshotPrefix);
            window.focus(&this.focus);
            cx.notify();
        }))
        .child(typed_field(theme, text, active))
}

fn snapshots(
    theme: &Theme,
    editing: Option<Field>,
    draft: &str,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Snapshots")
        .child(row_with_info(
            theme,
            "Save to",
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .w(px(320.))
                .child(folder_field(theme, &crate::prefs::snapshot_folder()))
                .child(
                    div()
                        .id("snapshot-browse")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.choose_snapshot_folder(cx);
                        }))
                        .child(browse_button(theme)),
                ),
        ))
        .child(row_with_info(
            theme,
            "File name prefix",
            prefix_field(theme, editing, draft, cx),
        ))
        .child(row_with_info(theme, "Format", snapshot_format(theme)))
        .child(row_with_info(
            theme,
            "Size",
            dropdown(theme, "Same as video"),
        ))
        .child(row_with_info(
            theme,
            "Number files sequentially",
            toggle(
                theme,
                "switch-number-sequentially",
                prefs::number_snapshots(),
                |_, window, _| {
                    prefs::set_number_snapshots(!prefs::number_snapshots());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Show a preview after capture",
            toggle(
                theme,
                "switch-preview-capture",
                prefs::preview_snapshots(),
                |_, window, _| {
                    prefs::set_preview_snapshots(!prefs::preview_snapshots());
                    window.refresh();
                },
            ),
        ))
}
