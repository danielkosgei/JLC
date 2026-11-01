//! Settings that the libVLC instance takes when it starts: subtitles and their
//! look, and the other options set on the instance. They are saved in
//! settings.toml under `[options]`, and a change restarts the playback engine so
//! it takes effect at once.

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

/// The command-line options the libVLC instance starts with, from these settings.
pub fn instance_args(options: &Options) -> Vec<String> {
    let mut args = Vec::new();
    if !options.subtitles_enabled {
        args.push("--no-spu".to_string());
    }
    if !options.subtitle_autoload {
        args.push("--no-sub-autodetect-file".to_string());
    }
    if let Some(code) = language_code(&options.subtitle_language) {
        args.push(format!("--sub-language={code}"));
    }
    if options.subtitle_encoding != "Automatic" {
        args.push(format!("--subsdec-encoding={}", options.subtitle_encoding));
    }
    if !options.subtitle_font.is_empty() {
        args.push(format!("--freetype-font={}", options.subtitle_font));
    }
    if options.subtitle_font_size > 0 {
        args.push(format!(
            "--freetype-fontsize={}",
            options.subtitle_font_size
        ));
    }
    args.push(if options.subtitle_bold {
        "--freetype-bold".to_string()
    } else {
        "--no-freetype-bold".to_string()
    });
    args.push(format!(
        "--freetype-color={}",
        decimal_colour(&options.subtitle_colour)
    ));
    let opacity = options.subtitle_opacity.min(100) * 255 / 100;
    args.push(format!("--freetype-opacity={opacity}"));
    args.push(format!(
        "--freetype-outline-color={}",
        decimal_colour(&options.subtitle_outline_colour)
    ));
    args.push(format!(
        "--freetype-shadow-opacity={}",
        if options.subtitle_shadow { 128 } else { 0 }
    ));
    match options.deinterlace.as_str() {
        "On" => args.push("--deinterlace=1".to_string()),
        "Off" => args.push("--deinterlace=0".to_string()),
        _ => {}
    }
    if let Some(method) = deinterlace_method_name(&options.deinterlace_method) {
        args.push(format!("--deinterlace-mode={method}"));
    }
    if options.aspect_ratio != "Automatic" {
        args.push(format!("--aspect-ratio={}", options.aspect_ratio));
    }
    if options.crop != "None" {
        args.push(format!("--crop={}", options.crop));
    }
    if !options.audio_enabled {
        args.push("--no-audio".to_string());
    }
    match options.replay_gain.as_str() {
        "Track" => args.push("--audio-replay-gain-mode=track".to_string()),
        "Album" => args.push("--audio-replay-gain-mode=album".to_string()),
        _ => {}
    }
    match options.hardware_decoding.as_str() {
        "Off" => args.push("--avcodec-hw=none".to_string()),
        "D3D11VA" => args.push("--avcodec-hw=d3d11va".to_string()),
        "DXVA2" => args.push("--avcodec-hw=dxva2".to_string()),
        _ => {}
    }
    if options.decoding_threads > 0 {
        args.push(format!("--avcodec-threads={}", options.decoding_threads));
    }
    if !options.drop_late_frames {
        args.push("--no-drop-late-frames".to_string());
    }
    match options.buffering.as_str() {
        "Low" => args.push("--network-caching=300".to_string()),
        "High" => args.push("--network-caching=3000".to_string()),
        _ => {}
    }
    if let Some(quality) = post_processing_quality(&options.post_processing) {
        args.push(format!("--postproc-q={quality}"));
    }
    if let Some(skip) = skip_loop_filter_value(&options.skip_loop_filter) {
        args.push(format!("--avcodec-skiploopfilter={skip}"));
    }
    if !options.seek_precisely {
        args.push("--input-fast-seek".to_string());
    }
    if !options.http_proxy.is_empty() {
        args.push(format!("--http-proxy={}", options.http_proxy));
    }
    args
}

/// The post-processing quality VLC takes, from 0 (off) to 6. `None` for the automatic choice.
fn post_processing_quality(choice: &str) -> Option<u32> {
    match choice {
        "Off" => Some(0),
        "Low" => Some(2),
        "Medium" => Some(4),
        "High" => Some(6),
        _ => None,
    }
}

/// The loop filter setting VLC takes, from 0 (never skipped) to 4 (always skipped).
/// `None` for the automatic choice.
fn skip_loop_filter_value(choice: &str) -> Option<u32> {
    match choice {
        "Never" => Some(0),
        "Non-reference frames" => Some(1),
        "Bidirectional frames" => Some(2),
        "Non-key frames" => Some(3),
        "Always" => Some(4),
        _ => None,
    }
}

/// The name VLC gives a deinterlacing method. `None` for the automatic choice.
pub fn deinterlace_method_name(method: &str) -> Option<&'static str> {
    match method {
        "Blend" => Some("blend"),
        "Bob" => Some("bob"),
        "Discard" => Some("discard"),
        "Linear" => Some("linear"),
        "Yadif" => Some("yadif"),
        "Yadif (2x)" => Some("yadif2x"),
        _ => None,
    }
}

/// The language code for a language name in the settings. `None` for the system's.
pub fn language_code(language: &str) -> Option<&'static str> {
    match language {
        "English" => Some("en"),
        "French" => Some("fr"),
        "German" => Some("de"),
        "Spanish" => Some("es"),
        "Japanese" => Some("ja"),
        _ => None,
    }
}

/// A "#rrggbb" colour as the decimal number VLC takes. Black if it isn't one.
fn decimal_colour(hex: &str) -> u32 {
    u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_add_no_arguments_that_change_playback() {
        let args = instance_args(&Options::default());
        assert!(!args.iter().any(|arg| arg == "--no-spu"));
        assert!(!args.iter().any(|arg| arg.starts_with("--sub-language")));
        assert!(args.iter().any(|arg| arg == "--freetype-color=16777215"));
        assert!(!args.iter().any(|arg| arg.starts_with("--crop")));
        assert!(!args.iter().any(|arg| arg.starts_with("--deinterlace")));
    }

    #[test]
    fn picture_choices_become_instance_arguments() {
        let options = Options {
            deinterlace: "On".into(),
            deinterlace_method: "Yadif (2x)".into(),
            aspect_ratio: "16:9".into(),
            crop: "4:3".into(),
            ..Options::default()
        };
        let args = instance_args(&options);
        assert!(args.iter().any(|arg| arg == "--deinterlace=1"));
        assert!(args.iter().any(|arg| arg == "--deinterlace-mode=yadif2x"));
        assert!(args.iter().any(|arg| arg == "--aspect-ratio=16:9"));
        assert!(args.iter().any(|arg| arg == "--crop=4:3"));
    }

    #[test]
    fn audio_choices_become_instance_arguments() {
        let options = Options {
            audio_enabled: false,
            replay_gain: "Album".into(),
            ..Options::default()
        };
        let args = instance_args(&options);
        assert!(args.iter().any(|arg| arg == "--no-audio"));
        assert!(
            args.iter()
                .any(|arg| arg == "--audio-replay-gain-mode=album")
        );
    }

    #[test]
    fn turning_subtitles_off_disables_them() {
        let options = Options {
            subtitles_enabled: false,
            ..Options::default()
        };
        assert!(instance_args(&options).iter().any(|arg| arg == "--no-spu"));
    }

    #[test]
    fn decoding_choices_become_instance_arguments() {
        let options = Options {
            post_processing: "Off".into(),
            skip_loop_filter: "Non-key frames".into(),
            ..Options::default()
        };
        let args = instance_args(&options);
        assert!(args.iter().any(|arg| arg == "--postproc-q=0"));
        assert!(args.iter().any(|arg| arg == "--avcodec-skiploopfilter=3"));
        let automatic = instance_args(&Options::default());
        assert!(!automatic.iter().any(|arg| arg.starts_with("--postproc-q")));
        assert!(
            !automatic
                .iter()
                .any(|arg| arg.starts_with("--avcodec-skiploopfilter"))
        );
    }

    #[test]
    fn fast_seek_is_off_unless_seeking_is_imprecise() {
        let default_args = instance_args(&Options::default());
        assert!(!default_args.iter().any(|arg| arg == "--input-fast-seek"));
        let options = Options {
            seek_precisely: false,
            ..Options::default()
        };
        assert!(
            instance_args(&options)
                .iter()
                .any(|arg| arg == "--input-fast-seek")
        );
    }

    #[test]
    fn http_proxy_becomes_an_instance_argument_only_when_set() {
        let default_args = instance_args(&Options::default());
        assert!(
            !default_args
                .iter()
                .any(|arg| arg.starts_with("--http-proxy"))
        );
        let options = Options {
            http_proxy: "http://proxy.example:8080".into(),
            ..Options::default()
        };
        assert!(
            instance_args(&options)
                .iter()
                .any(|arg| arg == "--http-proxy=http://proxy.example:8080")
        );
    }

    #[test]
    fn colours_become_decimal() {
        assert_eq!(decimal_colour("#000000"), 0);
        assert_eq!(decimal_colour("#ff0000"), 16711680);
    }
}
