//! The Video page of the settings window.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, widgets::*};
use crate::theme::Theme;

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`VideoSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    EnableVideo,
    StartFullscreen,
    StopScreensaver,
    Wallpaper,
    ScaleToWindow,
    NumberSequentially,
    PreviewAfterCapture,
}

pub struct VideoSettings {
    switches: [bool; 7],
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
                false, // StartFullscreen
                true,  // StopScreensaver
                false, // Wallpaper
                true,  // ScaleToWindow
                true,  // NumberSequentially
                true,  // PreviewAfterCapture
            ],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &VideoSettings,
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
        .child(snapshots(theme, settings, cx))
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
            switch(
                theme,
                settings,
                cx,
                "switch-start-fullscreen",
                Switch::StartFullscreen,
            ),
        ))
        .child(row_with_info(
            theme,
            "Stop the screensaver during playback",
            switch(
                theme,
                settings,
                cx,
                "switch-stop-screensaver",
                Switch::StopScreensaver,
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
    section(theme, "Picture")
        .child(crate::player::effects::adjust_row(theme, cx, 0, "Hue"))
        .child(crate::player::effects::adjust_row(
            theme,
            cx,
            1,
            "Brightness",
        ))
        .child(crate::player::effects::adjust_row(theme, cx, 2, "Contrast"))
        .child(crate::player::effects::adjust_row(
            theme,
            cx,
            3,
            "Saturation",
        ))
        .child(crate::player::effects::adjust_row(theme, cx, 4, "Gamma"))
        .child(row(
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

fn deinterlacing(theme: &Theme) -> impl IntoElement {
    section(theme, "Deinterlacing")
        .child(row_with_info(
            theme,
            "Deinterlacing",
            dropdown(theme, "Automatic"),
        ))
        .child(row_with_info(theme, "Method", dropdown(theme, "Automatic")))
}

fn framing(
    theme: &Theme,
    settings: &VideoSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Framing")
        .child(row_with_info(
            theme,
            "Aspect ratio",
            dropdown(theme, "Automatic"),
        ))
        .child(row_with_info(theme, "Crop", dropdown(theme, "None")))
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

fn snapshots(
    theme: &Theme,
    settings: &VideoSettings,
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
            value_field(theme, "1"),
        ))
        .child(row_with_info(theme, "Format", dropdown(theme, "PNG")))
        .child(row_with_info(
            theme,
            "Size",
            dropdown(theme, "Same as video"),
        ))
        .child(row_with_info(
            theme,
            "Number files sequentially",
            switch(
                theme,
                settings,
                cx,
                "switch-number-sequentially",
                Switch::NumberSequentially,
            ),
        ))
        .child(row_with_info(
            theme,
            "Show a preview after capture",
            switch(
                theme,
                settings,
                cx,
                "switch-preview-capture",
                Switch::PreviewAfterCapture,
            ),
        ))
}
