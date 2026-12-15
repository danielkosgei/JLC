//! Playback options: subtitles and their look, and the other settings the
//! GStreamer engine uses. They are saved in settings.toml under `[options]`, and
//! a change restarts the playback engine so it takes effect at once.

use serde::{Deserialize, Serialize};

/// The saved options. A value left out of the file keeps its default.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    /// Whether subtitles are shown at all.
    pub subtitles_enabled: bool,
    /// Whether subtitle files next to a video are loaded automatically.
    pub subtitle_autoload: bool,
    /// The preferred subtitle language, as a language code. Empty means the system's.
    pub subtitle_language: String,
    /// The character encoding of subtitle files. "Automatic" lets VLC decide.
    pub subtitle_encoding: String,
    /// The font for subtitles. Empty means the system's default.
    pub subtitle_font: String,
    /// The subtitle size in pixels. Zero means automatic.
    pub subtitle_font_size: u32,
    pub subtitle_bold: bool,
    /// The subtitle text colour, as "#rrggbb".
    pub subtitle_colour: String,
    /// How opaque the subtitle text is, from 0 to 100 percent.
    pub subtitle_opacity: u32,
    /// The colour of the outline around subtitle text, as "#rrggbb".
    pub subtitle_outline_colour: String,
    pub subtitle_shadow: bool,
    /// Deinterlacing: "Automatic", "On" or "Off".
    pub deinterlace: String,
    /// The deinterlacing method. "Automatic" lets VLC choose.
    pub deinterlace_method: String,
    /// The aspect ratio the video is shown at. "Automatic" keeps the file's.
    pub aspect_ratio: String,
    /// The crop ratio. "None" keeps the whole picture.
    pub crop: String,
    /// Whether audio plays at all.
    pub audio_enabled: bool,
    /// Replay gain: "Off", "Track" or "Album".
    pub replay_gain: String,
    /// Hardware decoding: "Automatic", "Off", "D3D11VA" or "DXVA2".
    pub hardware_decoding: String,
    /// The number of decoding threads. Zero means automatic.
    pub decoding_threads: u32,
    /// Whether frames that come too late are dropped to keep up.
    pub drop_late_frames: bool,
    /// How much network stream is buffered: "Low", "Normal" or "High".
    pub buffering: String,
    /// The H.264 post-processing quality: "Automatic", "Off", "Low", "Medium" or "High".
    pub post_processing: String,
    /// Which frames skip the H.264 loop filter: "Automatic", "Never", "Non-reference frames",
    /// "Bidirectional frames", "Non-key frames" or "Always".
    pub skip_loop_filter: String,
    /// The HTTP proxy network streams go through, as a URL. Empty means the system's.
    pub http_proxy: String,
    /// Whether seeking lands on the exact frame. Off seeks to the nearest key frame, which is faster.
    pub seek_precisely: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            subtitles_enabled: true,
            subtitle_autoload: true,
            subtitle_language: String::new(),
            subtitle_encoding: "Automatic".into(),
            subtitle_font: String::new(),
            subtitle_font_size: 0,
            subtitle_bold: false,
            subtitle_colour: "#ffffff".into(),
            subtitle_opacity: 100,
            subtitle_outline_colour: "#000000".into(),
            subtitle_shadow: false,
            deinterlace: "Automatic".into(),
            deinterlace_method: "Automatic".into(),
            aspect_ratio: "Automatic".into(),
            crop: "None".into(),
            audio_enabled: true,
            replay_gain: "Off".into(),
            hardware_decoding: "Automatic".into(),
            decoding_threads: 0,
            drop_late_frames: true,
            buffering: "Normal".into(),
            post_processing: "Automatic".into(),
            skip_loop_filter: "Automatic".into(),
            seek_precisely: true,
            http_proxy: String::new(),
        }
    }
}

/// Whether the options are all at their defaults, so they are left out of the file.
pub fn options_are_default(options: &Options) -> bool {
    *options == Options::default()
}
