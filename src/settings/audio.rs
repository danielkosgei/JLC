//! The Audio page of the settings window.
//!
//! Built from exported PNGs, not the Figma data, so exact spacing is
//! approximate. The page is cut off after "Stereo widening" in the exports,
//! so the rows below it are not built.

use gpui::{prelude::*, *};

use super::{
    SettingsWindow,
    slider::stop_slider,
    subtitles::{option_cycle, option_toggle},
    widgets::*,
};
use crate::{player::icon::icon, prefs, theme::Theme};

const REPLAY_GAIN: &[&str] = &["Off", "Track", "Album"];

/// Height of each equalizer track, in pixels.
const EQ_TRACK: f32 = 320.;

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`AudioSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    NormalizeLoudness,
    NightMode,
    Equalizer,
    TwoPass,
    SpatialAudio,
    StereoWidening,
}

#[derive(Default)]
pub struct AudioSettings {
    switches: [bool; 6],
}

impl AudioSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

pub fn page(
    theme: &Theme,
    settings: &AudioSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(output(theme))
        .child(volume(theme))
        .child(loudness(theme, settings, cx))
        .child(effects(theme, settings, cx))
}

/// A toggle wired to flip `which` on the settings window.
fn switch(
    theme: &Theme,
    settings: &AudioSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.audio.flip(which);
            cx.notify();
        }),
    )
}

fn output(theme: &Theme) -> impl IntoElement {
    section(theme, "Output")
        .child(row_with_info(
            theme,
            "Enable audio",
            option_toggle(
                theme,
                "switch-enable-audio",
                prefs::load().unwrap_or_default().options.audio_enabled,
                |options, on| options.audio_enabled = on,
            ),
        ))
        .child(row_with_info(
            theme,
            "Output device",
            dropdown(theme, "System default"),
        ))
        .child(row_with_info(
            theme,
            "Speaker setup",
            dropdown(theme, "Automatic"),
        ))
}

fn volume(theme: &Theme) -> impl IntoElement {
    section(theme, "Volume")
        .child(row(theme, "Maximum volume", max_volume(theme)))
        .child(row_with_info(
            theme,
            "Startup volume",
            startup_volume(theme),
        ))
        .child(row_with_info(theme, "Volume step", volume_step(theme)))
}

const MAX_VOLUME_LABELS: &[&str] = &["100%", "200%", "300%"];
const MAX_VOLUMES: &[u32] = &[100, 200, 300];

/// The loudest volume, as a slider with a stop for each choice. Saved as the
/// stop is picked, and the volume keys stop at it.
fn max_volume(theme: &Theme) -> impl IntoElement {
    let current = crate::prefs::max_volume() as u32;
    let index = MAX_VOLUMES
        .iter()
        .position(|stop| *stop == current)
        .unwrap_or(1);
    stop_slider(theme, index, MAX_VOLUME_LABELS, |index| {
        crate::prefs::set_max_volume(MAX_VOLUMES[index])
    })
}

/// How much the Up and Down keys change the volume, in percent. Saved straight
/// away, and the next key press uses it.
fn volume_step(theme: &Theme) -> impl IntoElement {
    let step = crate::prefs::volume_step();
    stepper(theme, 1, format!("{step}%"), move |delta, window, _| {
        crate::prefs::set_volume_step((step as i32 + delta).max(1) as u32);
        window.refresh();
    })
}

/// Either remember the last volume, or start at a fixed value.
fn startup_volume(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .w(px(320.))
        .p(px(2.))
        .rounded(px(6.))
        .bg(theme.settings_field)
        .child(
            div()
                .flex()
                .items_center()
                .h(px(36.))
                .px(px(14.))
                .rounded(px(4.))
                .bg(theme.seek_played)
                .text_sm()
                .text_color(theme.accent)
                .child("Remember last volume"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(36.))
                .px(px(14.))
                .rounded(px(4.))
                .bg(theme.settings_search)
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.fg_disabled)
                        .child("Always starts at:"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(100.))
                        .h(px(28.))
                        .rounded(px(4.))
                        .bg(theme.settings_field)
                        .text_sm()
                        .text_color(theme.fg_disabled)
                        .child("200%"),
                ),
        )
}

fn loudness(
    theme: &Theme,
    settings: &AudioSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Loudness")
        .child(row_with_info(
            theme,
            "Normalize loudness",
            switch(
                theme,
                settings,
                cx,
                "switch-normalize-loudness",
                Switch::NormalizeLoudness,
            ),
        ))
        .child(row_with_info(
            theme,
            "Target level",
            value_field(theme, "1"),
        ))
        .child(row_with_info(
            theme,
            "Night mode",
            switch(theme, settings, cx, "switch-night-mode", Switch::NightMode),
        ))
        .child(row_with_info(
            theme,
            "Replay gain",
            option_cycle(
                theme,
                REPLAY_GAIN,
                &prefs::load().unwrap_or_default().options.replay_gain,
                |options, value| options.replay_gain = value.to_string(),
            ),
        ))
        .child(row_with_info(
            theme,
            "Replay gain preamp",
            value_field(theme, "0.0"),
        ))
}

fn effects(
    theme: &Theme,
    settings: &AudioSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Effects")
        .child(row_with_info(
            theme,
            "Equalizer",
            switch(theme, settings, cx, "switch-equalizer", Switch::Equalizer),
        ))
        .child(row_with_info(
            theme,
            "Equalizer preset",
            dropdown(theme, "None"),
        ))
        .child(equalizer(theme))
        .child(row_with_info(
            theme,
            "Two-pass",
            switch(theme, settings, cx, "switch-two-pass", Switch::TwoPass),
        ))
        .child(row_with_info(
            theme,
            "Spatial audio",
            switch(
                theme,
                settings,
                cx,
                "switch-spatial-audio",
                Switch::SpatialAudio,
            ),
        ))
        .child(row_with_info(
            theme,
            "Spatial audio mode",
            dropdown(theme, "Headphone virtualization"),
        ))
        .child(row_with_info(
            theme,
            "Stereo widening",
            switch(
                theme,
                settings,
                cx,
                "switch-stereo-widening",
                Switch::StereoWidening,
            ),
        ))
}

/// The equalizer panel: a preamp and ten bands, each a vertical slider with
/// its value underneath. Values are fixed until playback is wired up.
fn equalizer(theme: &Theme) -> impl IntoElement {
    let bands = [
        ("60 Hz", "0.0 dB"),
        ("170 Hz", "0.0 dB"),
        ("310 Hz", "0.0 dB"),
        ("600 Hz", "0.0 dB"),
        ("1 KHz", "0.0 dB"),
        ("3 KHz", "0.0 dB"),
        ("6 KHz", "0.0 dB"),
        ("12 KHz", "0.0 dB"),
        ("14 KHz", "0.0 dB"),
        ("16 KHz", "0.0 dB"),
    ];

    let mut columns = div().flex().w_full().gap(px(4.)).child(band(
        theme,
        "Preamp",
        "12.0 dB",
        // 12 dB on a range of -20 dB to +20 dB.
        0.5 + 12.0 / 40.0,
    ));
    for (label, value) in bands {
        columns = columns.child(band(theme, label, value, 0.5));
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .w_full()
        .py(px(12.))
        .rounded(px(4.))
        .bg(theme.settings_option)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_sm()
                .text_color(theme.fg_secondary)
                .child("Close Equalizer")
                .child(icon("settings-chevron-down", px(24.), theme.fg_secondary)),
        )
        .child(columns)
}

/// One equalizer column. `fraction` is 0.0 at the bottom of the track and 1.0 at the top.
fn band(
    theme: &Theme,
    label: &'static str,
    value: &'static str,
    fraction: f32,
) -> impl IntoElement {
    let track = div()
        .relative()
        .w(px(8.))
        .h(px(EQ_TRACK))
        .rounded(px(4.))
        .bg(theme.seek_track)
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .w_full()
                .h(px(fraction * EQ_TRACK))
                .rounded(px(4.))
                .bg(theme.seek_played),
        )
        .child(
            div()
                .absolute()
                .left(px(-8.))
                .top(px((1.0 - fraction) * EQ_TRACK - 4.))
                .w(px(24.))
                .h(px(8.))
                .rounded(px(4.))
                .bg(theme.accent),
        );

    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .gap(px(10.))
        .child(track)
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.fg_tertiary)
                .child(label),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(28.))
                .rounded(px(4.))
                .bg(theme.seek_track)
                .text_size(px(12.))
                .text_color(theme.fg_secondary)
                .child(value),
        )
}
