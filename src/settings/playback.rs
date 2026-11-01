//! The Playback page of the settings window.

use gpui::{prelude::*, *};

use super::{SettingsWindow, general::advanced_options, subtitles::option_toggle, widgets::*};
use crate::{prefs, theme::Theme};

/// The ON/OFF switches on this page. The discriminant is the index into
/// [`PlaybackSettings::switches`].
#[derive(Clone, Copy)]
pub enum Switch {
    PauseOtherAudio,
    ShowThumbnail,
    LoadMatchingMkv,
}

pub struct PlaybackSettings {
    switches: [bool; 3],
}

impl PlaybackSettings {
    fn is_on(&self, switch: Switch) -> bool {
        self.switches[switch as usize]
    }

    pub fn flip(&mut self, switch: Switch) {
        let value = &mut self.switches[switch as usize];
        *value = !*value;
    }
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        // Every switch starts ON in the design.
        Self {
            switches: [true; 3],
        }
    }
}

pub fn page(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .w_full()
        .child(startup(theme, settings, cx))
        .child(tracks(theme))
        .child(order(theme))
        .child(seeking(theme, settings, cx))
        .child(files_and_discs(theme, settings, cx))
        .child(advanced_options(theme))
}

/// A toggle wired to flip `which` on the settings window.
fn switch(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
    id: &'static str,
    which: Switch,
) -> impl IntoElement {
    toggle(
        theme,
        id,
        settings.is_on(which),
        cx.listener(move |this, _, _, cx| {
            this.playback.flip(which);
            cx.notify();
        }),
    )
}

fn startup(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Startup")
        .child(row_with_info(
            theme,
            "Continue where you left off",
            // Shown Always, Never; saved as on and off.
            segmented(
                theme,
                &["Always", "Never"],
                if crate::prefs::resume_playback() {
                    0
                } else {
                    1
                },
                |index, window, _| {
                    crate::prefs::set_resume_playback(index == 0);
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Start playing as soon as a file opens",
            toggle(
                theme,
                "switch-start-playing",
                crate::prefs::start_playing(),
                |_, window, _| {
                    crate::prefs::set_start_playing(!crate::prefs::start_playing());
                    window.refresh();
                },
            ),
        ))
        .child(row(theme, "Default playback speed", speed_stepper(theme)))
        .child(row_with_info(
            theme,
            "Pause when another app uses audio",
            switch(
                theme,
                settings,
                cx,
                "switch-pause-other-audio",
                Switch::PauseOtherAudio,
            ),
        ))
}

/// The speeds a file can start at, from slowest to fastest.
const SPEEDS: [f32; 8] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

/// The default speed, with − and + that move one step through `SPEEDS`.
fn speed_stepper(theme: &Theme) -> impl IntoElement {
    let rate = crate::prefs::default_rate();
    let index = SPEEDS
        .iter()
        .position(|speed| (speed - rate).abs() < 0.001)
        .unwrap_or(3);
    stepper(
        theme,
        SPEEDS.as_ptr() as u64,
        format!("{}x", SPEEDS[index]),
        move |step, window, _| {
            let next = (index as i32 + step).clamp(0, SPEEDS.len() as i32 - 1) as usize;
            crate::prefs::set_default_rate(SPEEDS[next]);
            window.refresh();
        },
    )
}

fn tracks(theme: &Theme) -> impl IntoElement {
    section(theme, "Tracks")
        .child(row_with_info(
            theme,
            "Preferred video quality",
            dropdown(theme, "Best available"),
        ))
        .child(row_with_info(
            theme,
            "Preferred menu language",
            dropdown(theme, "English"),
        ))
        .child(row_with_info(
            theme,
            "Default audio track",
            value_field(theme, "1"),
        ))
        .child(row_with_info(
            theme,
            "Default subtitle track",
            value_field(theme, "1"),
        ))
}

fn order(theme: &Theme) -> impl IntoElement {
    section(theme, "Order")
        .child(row_with_info(
            theme,
            "Repeat",
            // Shown Off, One, All; saved as 0, 1, 2.
            segmented(
                theme,
                &["Off", "One", "All"],
                crate::prefs::repeat() as usize,
                |index, window, _| {
                    crate::prefs::set_repeat(index as u8);
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Shuffle",
            toggle(
                theme,
                "switch-shuffle",
                crate::prefs::shuffle(),
                |_, window, _| {
                    crate::prefs::set_shuffle(!crate::prefs::shuffle());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "Stop after each item",
            toggle(
                theme,
                "switch-stop-after-each",
                crate::prefs::stop_after_each(),
                |_, window, _| {
                    crate::prefs::set_stop_after_each(!crate::prefs::stop_after_each());
                    window.refresh();
                },
            ),
        ))
        .child(row_with_info(
            theme,
            "When playback finishes",
            dropdown(theme, "Stop"),
        ))
}

fn seeking(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Seeking")
        .child(row_with_info(
            theme,
            "Seek precisely",
            option_toggle(
                theme,
                "switch-seek-precisely",
                prefs::load().unwrap_or_default().options.seek_precisely,
                |options, on| options.seek_precisely = on,
            ),
        ))
        .child(row_with_info(
            theme,
            "Show thumbnail while scrubbing",
            switch(
                theme,
                settings,
                cx,
                "switch-show-thumbnail",
                Switch::ShowThumbnail,
            ),
        ))
}

fn files_and_discs(
    theme: &Theme,
    settings: &PlaybackSettings,
    cx: &Context<SettingsWindow>,
) -> impl IntoElement {
    section(theme, "Files & Discs")
        .child(row_with_info(
            theme,
            "Default optical drive",
            dropdown(theme, "-"),
        ))
        .child(row_with_info(
            theme,
            "Repair damaged AVI files",
            dropdown(theme, "Ask"),
        ))
        .child(row_with_info(
            theme,
            "Load matching .mkv files from the same folder",
            switch(
                theme,
                settings,
                cx,
                "switch-load-mkv",
                Switch::LoadMatchingMkv,
            ),
        ))
}
