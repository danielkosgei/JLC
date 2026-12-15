//! The media engine: GStreamer, through one `playbin` that the app owns.
//!
//! Frames come out of an `appsink` as BGRA, which gpui draws directly. The UI
//! reads [`Snapshot`] and calls the commands here. A timer calls [`pump`] a few
//! times a second, which applies the bus messages and video frames to the
//! snapshot and redraws the windows.

use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};

use gpui::{App, AsyncApp, Bounds, Global, Pixels, RenderImage};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;

use crate::{media, progress};

/// How often the bus and video frames are applied to the UI. About one frame at
/// 60 Hz, so video isn't held back by the timer.
const PUMP_INTERVAL: Duration = Duration::from_millis(16);

/// How often the playing position is saved, in milliseconds.
const SAVE_INTERVAL_MS: i64 = 5_000;

/// A video resumes from its saved position only past this point.
const RESUME_MIN_MS: i64 = 5_000;

/// The volume a new player starts at, as a percentage.
const START_VOLUME: i32 = 50;

pub const SKIP_SEEK: i64 = 15_000;

/// The centre frequencies of GStreamer's ten-band equalizer, in Hz.
const BAND_HZ: [f32; 10] = [
    29.0, 59.0, 119.0, 237.0, 474.0, 947.0, 1889.0, 3770.0, 7523.0, 15011.0,
];

/// The playbin flags that switch audio and subtitles on and off.
const PLAY_FLAG_AUDIO: u32 = 1 << 1;
const PLAY_FLAG_TEXT: u32 = 1 << 2;

pub struct Engine {
    playbin: gst::Element,
    bus: gst::Bus,
    /// The latest decoded picture, written by the appsink's thread.
    frames: Arc<Mutex<FrameSlot>>,
    /// The last frame number applied to the UI.
    applied_frame: u64,
    /// The video frame to draw now.
    frame: Option<Arc<RenderImage>>,
    /// Frames replaced or stopped. The window that drew them drops them.
    retired: Vec<Arc<RenderImage>>,
    /// The `audioamplify` element that holds the preamp.
    preamp: gst::Element,
    /// The `equalizer-10bands` element.
    equalizer: gst::Element,
    /// The `videobalance` element for hue, brightness, contrast and saturation.
    balance: gst::Element,
    /// The `gamma` element.
    gamma: gst::Element,
    /// The equalizer's preamp and band gains, in decibels.
    preamp_db: f32,
    band_db: [f32; 10],
    /// The Essential adjustments, in the ranges of [`Adjust::range`].
    adjust_values: [f32; 5],
    now: Snapshot,
    /// Where the current video resumes once it starts playing.
    resume_at: Option<i64>,
    /// The playback rate to apply once a file starts playing.
    rate: f64,
    /// Whether seeks land on the exact frame rather than the nearest key frame.
    precise_seek: bool,
    /// The position last saved for the current video, in milliseconds.
    last_saved: i64,
    /// Files queued to play after the current one, first to last.
    queue: Vec<PathBuf>,
    /// Where each slider was last painted: the preamp, then each band.
    band_bounds: Vec<BandBounds>,
    /// Where each Essential slider was last painted, in the order of `ADJUSTMENTS`.
    adjust_bounds: Vec<BandBounds>,
    /// Where the audio and subtitle delay sliders were last painted: audio, then subtitles.
    delay_bounds: Vec<BandBounds>,
}

/// The newest decoded picture, as BGRA. `pixels` is taken by [`pump`].
#[derive(Default)]
struct FrameSlot {
    seq: u64,
    width: u32,
    height: u32,
    pixels: Option<Vec<u8>>,
}

/// Where an equalizer slider was last painted, for turning a pointer position
/// into a gain.
pub type BandBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

/// One slider of the equalizer: the preamp, or a band.
pub struct Band {
    pub label: String,
    /// From -20 to 20 dB.
    pub gain: f32,
}

impl Global for Engine {}

/// The state of the player, as the UI shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Opening,
    Buffering,
    Playing,
    Paused,
    Stopped,
    Ended,
    Error,
}

/// The playback values the UI shows. Each command updates it straight away,
/// and the bus messages correct it.
#[derive(Clone)]
pub struct Snapshot {
    pub state: State,
    /// The file that is loaded, if any.
    pub current: Option<PathBuf>,
    /// Milliseconds into the file. Negative when nothing is loaded.
    pub time: i64,
    /// Milliseconds. Negative when unknown.
    pub length: i64,
    /// From 0.0 to 1.0 through the file.
    pub position: f32,
    /// From 0 to 200, where above 100 boosts the sound.
    pub volume: i32,
    pub muted: bool,
    /// Why the current file could not be played, if it could not.
    pub message: Option<String>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            state: State::Idle,
            current: None,
            time: -1,
            length: -1,
            position: 0.0,
            volume: START_VOLUME,
            muted: false,
            message: None,
        }
    }
}

impl Snapshot {
    pub fn playing(&self) -> bool {
        self.state == State::Playing
    }

    /// The file name shown in the player, or a placeholder when nothing is loaded.
    pub fn title(&self) -> String {
        self.current
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Nothing playing".into())
    }
}

/// A track of the current file. Id -1 is "Disable", as in the track menus.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub id: i32,
    pub name: String,
}

/// The audio and subtitle tracks of the current file, and which are playing.
#[derive(Default)]
pub struct Tracks {
    pub audio: Vec<Track>,
    pub audio_current: i32,
    pub subtitles: Vec<Track>,
    pub subtitle_current: i32,
}

/// Why GStreamer could not start, kept so the player can say so.
pub struct Unavailable(pub String);

impl Global for Unavailable {}

/// Records why the engine could not start.
pub fn set_unavailable(cx: &mut App, reason: String) {
    cx.set_global(Unavailable(reason));
}

/// What the player should say instead of a picture: why playback is unavailable,
/// or why the current file could not be played.
pub fn notice(cx: &App) -> Option<String> {
    cx.try_global::<Unavailable>()
        .map(|unavailable| unavailable.0.clone())
        .or_else(|| snapshot(cx).message)
}

/// The engine, or nothing if GStreamer didn't start. Commands do nothing without it.
fn engine_mut(cx: &mut App) -> Option<&mut Engine> {
    cx.has_global::<Engine>().then(|| cx.global_mut::<Engine>())
}

/// Starts GStreamer and builds the player. Call once at startup.
pub fn init(cx: &mut App) -> Result<(), String> {
    gst::init().map_err(|err| format!("GStreamer could not start: {err}"))?;
    let saved = crate::prefs::load().unwrap_or_default();
    let options = saved.options;

    let playbin = gst::ElementFactory::make("playbin")
        .build()
        .map_err(|err| format!("playbin is missing: {err}"))?;

    // Preamp and equalizer: audioamplify feeds the ten-band equalizer.
    let audio_filter = gst::parse::bin_from_description(
        "audioconvert ! audioamplify name=preamp ! equalizer-10bands name=equalizer ! audioconvert",
        true,
    )
    .map_err(|err| err.to_string())?;
    let preamp = audio_filter
        .by_name("preamp")
        .ok_or("audioamplify is missing")?;
    let equalizer = audio_filter
        .by_name("equalizer")
        .ok_or("equalizer-10bands is missing")?;

    // Video: colour balance and gamma, then the picture goes to the appsink.
    let video_sink = gst::parse::bin_from_description(
        "videoconvert ! videobalance name=balance ! gamma name=gamma ! videoconvert ! videoscale ! appsink name=frames sync=true max-buffers=1 drop=true",
        true,
    )
    .map_err(|err| err.to_string())?;
    let balance = video_sink
        .by_name("balance")
        .ok_or("videobalance is missing")?;
    let gamma = video_sink.by_name("gamma").ok_or("gamma is missing")?;
    let frames_sink: gst_app::AppSink = video_sink
        .by_name("frames")
        .ok_or("appsink is missing")?
        .downcast()
        .map_err(|_| "appsink has the wrong type".to_string())?;
    frames_sink.set_caps(Some(
        &gst::Caps::builder("video/x-raw")
            .field("format", "BGRA")
            .build(),
    ));

    let frames = Arc::new(Mutex::new(FrameSlot::default()));
    let slot = frames.clone();
    frames_sink.set_callbacks(
        gst_app::AppSinkCallbacks::builder()
            .new_sample(move |sink| {
                let sample = sink.pull_sample().map_err(|_| gst::FlowError::Eos)?;
                let caps = sample.caps().ok_or(gst::FlowError::Error)?;
                let structure = caps.structure(0).ok_or(gst::FlowError::Error)?;
                let width = structure
                    .get::<i32>("width")
                    .map_err(|_| gst::FlowError::Error)?;
                let height = structure
                    .get::<i32>("height")
                    .map_err(|_| gst::FlowError::Error)?;
                let buffer = sample.buffer().ok_or(gst::FlowError::Error)?;
                let map = buffer.map_readable().map_err(|_| gst::FlowError::Error)?;
                if let Ok(mut slot) = slot.lock() {
                    slot.width = width as u32;
                    slot.height = height as u32;
                    slot.pixels = Some(map.as_slice().to_vec());
                    slot.seq += 1;
                }
                Ok(gst::FlowSuccess::Ok)
            })
            .build(),
    );

    let audio_filter: gst::Element = audio_filter.upcast();
    let video_sink: gst::Element = video_sink.upcast();
    playbin.set_property("audio-filter", &audio_filter);
    playbin.set_property("video-sink", &video_sink);
    playbin.set_property("volume", f64::from(START_VOLUME) / 100.0);
    if !options.subtitle_font.is_empty() {
        playbin.set_property("subtitle-font-desc", options.subtitle_font.as_str());
    }
    set_play_flags(&playbin, PLAY_FLAG_AUDIO, options.audio_enabled);
    set_play_flags(&playbin, PLAY_FLAG_TEXT, options.subtitles_enabled);

    let bus = playbin.bus().ok_or("playbin has no bus")?;
    let band_count = BAND_HZ.len();
    let engine = Engine {
        playbin,
        bus,
        frames,
        applied_frame: 0,
        frame: None,
        retired: Vec::new(),
        preamp,
        equalizer,
        balance,
        gamma,
        preamp_db: 0.0,
        band_db: [0.0; 10],
        adjust_values: ADJUSTMENTS.map(Adjust::default_value),
        now: Snapshot::default(),
        resume_at: None,
        rate: 1.0,
        precise_seek: options.seek_precisely,
        last_saved: 0,
        queue: Vec::new(),
        band_bounds: (0..=band_count).map(|_| Rc::new(Cell::new(None))).collect(),
        adjust_bounds: (0..ADJUSTMENTS.len())
            .map(|_| Rc::new(Cell::new(None)))
            .collect(),
        delay_bounds: (0..2).map(|_| Rc::new(Cell::new(None))).collect(),
    };
    apply_adjustments(&engine);
    cx.set_global(engine);
    Ok(())
}

/// Starts the playback engine again, so options it starts with take effect. The
/// file that was playing starts again from where it was.
pub fn restart(cx: &mut App) {
    let current = snapshot(cx).current;
    if let Some(engine) = cx.try_global::<Engine>() {
        let _ = engine.playbin.set_state(gst::State::Null);
    }
    cx.remove_global::<Engine>();
    if let Err(reason) = init(cx) {
        set_unavailable(cx, reason);
        return;
    }
    if let Some(path) = current {
        let _ = open(cx, &path);
    }
    cx.refresh_windows();
}

/// Starts the timer that applies the player's events to the UI.
pub fn start_pump(cx: &mut App) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        loop {
            cx.background_executor().timer(PUMP_INTERVAL).await;
            cx.update(pump);
        }
    })
    .detach();
}

/// What the UI should show. With no engine, nothing is playing.
pub fn snapshot(cx: &App) -> Snapshot {
    cx.try_global::<Engine>()
        .map(|engine| engine.now.clone())
        .unwrap_or_default()
}

/// The video frame to draw, if one has arrived.
pub fn frame(cx: &App) -> Option<Arc<RenderImage>> {
    cx.try_global::<Engine>()?.frame.clone()
}

/// Frames that are no longer drawn. The window must drop each one with
/// `drop_image`, so its texture is freed.
pub fn take_retired(cx: &mut App) -> Vec<Arc<RenderImage>> {
    engine_mut(cx)
        .map(|engine| std::mem::take(&mut engine.retired))
        .unwrap_or_default()
}

/// Applies the bus messages and video frames since the last call. When playback
/// reaches the end of a file, the next file starts.
pub fn pump(cx: &mut App) {
    if !cx.has_global::<Engine>() {
        return;
    }
    let mut ended = false;
    let mut errored: Option<String> = None;
    let mut started = false;
    {
        let engine = cx.global_mut::<Engine>();
        let messages: Vec<gst::Message> = std::iter::from_fn(|| engine.bus.pop()).collect();
        let picture = take_new_frame(engine);
        if let Some(image) = picture.and_then(render_image) {
            engine.retired.extend(engine.frame.replace(image));
        }
        for message in messages {
            match message.view() {
                gst::MessageView::StateChanged(change) => {
                    // Only the playbin's own state matters, not its children's.
                    if message.src() != Some(engine.playbin.upcast_ref::<gst::Object>()) {
                        continue;
                    }
                    let now = &mut engine.now;
                    match change.current() {
                        gst::State::Playing if now.state != State::Buffering => {
                            if now.state != State::Playing {
                                started = true;
                            }
                            now.state = State::Playing;
                            crate::screensaver::set_playing(true);
                        }
                        gst::State::Paused if now.state != State::Buffering => {
                            now.state = State::Paused;
                            crate::screensaver::set_playing(false);
                        }
                        gst::State::Ready | gst::State::Null if now.current.is_some() => {
                            now.state = State::Stopped;
                            crate::screensaver::set_playing(false);
                        }
                        _ => {}
                    }
                }
                gst::MessageView::Buffering(buffering) => {
                    let now = &mut engine.now;
                    if buffering.percent() < 100 {
                        now.state = State::Buffering;
                    } else if now.state == State::Buffering {
                        now.state = State::Playing;
                    }
                }
                gst::MessageView::Eos(_) => {
                    engine.now.state = State::Ended;
                    crate::screensaver::set_playing(false);
                    ended = true;
                }
                gst::MessageView::Error(error) => {
                    errored = Some(error.error().message().to_string());
                }
                _ => {}
            }
        }
        if started {
            // A video resumes where it was left, and keeps its speed, once it plays.
            if let Some(ms) = engine.resume_at.take() {
                seek_to_ns(engine, ms as u64 * 1_000_000, None);
            }
            if (engine.rate - 1.0).abs() > f64::EPSILON
                && let Some(at) = engine.playbin.query_position::<gst::ClockTime>()
            {
                seek_rate(engine, at.nseconds(), engine.rate);
            }
        }
        update_times(engine);
    }

    let (timed, last_saved) = {
        let engine = cx.global::<Engine>();
        (engine.now.time >= 0, engine.last_saved)
    };
    if timed && snapshot(cx).time - last_saved >= SAVE_INTERVAL_MS {
        remember(cx);
    }
    if let Some(reason) = errored {
        let message = format!("This file could not be played: {reason}");
        let engine = cx.global_mut::<Engine>();
        engine.now.state = State::Error;
        engine.now.message = Some(message.clone());
        crate::screensaver::set_playing(false);
        crate::alert::error(cx, "Playback failed", message);
    }
    if ended {
        let now = snapshot(cx);
        if let Some(path) = now.current.as_deref() {
            progress::set(cx, path, now.length, now.length);
        }
        advance(cx);
    }
    cx.refresh_windows();
}

/// Takes the newest picture if it is one the UI has not seen, as pixels for gpui.
fn take_new_frame(engine: &mut Engine) -> Option<(u32, u32, Vec<u8>)> {
    let mut slot = engine.frames.lock().ok()?;
    if slot.seq == engine.applied_frame || slot.width == 0 {
        return None;
    }
    engine.applied_frame = slot.seq;
    let pixels = slot.pixels.take()?;
    Some((slot.width, slot.height, pixels))
}

/// Wraps a decoded BGRA picture for gpui, which draws BGRA.
fn render_image((width, height, pixels): (u32, u32, Vec<u8>)) -> Option<Arc<RenderImage>> {
    let pixels = image::RgbaImage::from_raw(width, height, pixels)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// Copies the playing position, length, volume and mute into the snapshot.
fn update_times(engine: &mut Engine) {
    if engine.now.current.is_none() {
        return;
    }
    if let Some(time) = engine.playbin.query_position::<gst::ClockTime>() {
        engine.now.time = (time.nseconds() / 1_000_000) as i64;
    }
    if let Some(length) = engine.playbin.query_duration::<gst::ClockTime>() {
        engine.now.length = (length.nseconds() / 1_000_000) as i64;
    }
    if engine.now.length > 0 && engine.now.time >= 0 {
        engine.now.position = (engine.now.time as f32 / engine.now.length as f32).clamp(0.0, 1.0);
    }
    engine.now.volume = (engine.playbin.property::<f64>("volume") * 100.0).round() as i32;
    engine.now.muted = engine.playbin.property::<bool>("mute");
}

/// Saves where the current video was left, so it can resume later.
fn remember(cx: &mut App) {
    let Some(engine) = cx.try_global::<Engine>() else {
        return;
    };
    let now = engine.now.clone();
    let (Some(path), time, length) = (now.current, now.time, now.length) else {
        return;
    };
    // Streams aren't files, so there is nothing to resume.
    if time < 0 || length <= 0 || !path.exists() || media::is_audio(&path) {
        return;
    }
    progress::set(cx, &path, time, length);
    cx.global_mut::<Engine>().last_saved = time;
}

/// Loads a file and starts it, from where it was left.
pub fn open(cx: &mut App, path: &Path) -> Result<(), String> {
    remember(cx);
    let resume = progress::get(cx, path)
        .filter(|mark| !mark.watched() && mark.time > RESUME_MIN_MS)
        .filter(|_| crate::prefs::resume_playback())
        .map(|mark| mark.time);
    let Some(engine) = engine_mut(cx) else {
        return Err("playback is unavailable".into());
    };
    let uri = gst::glib::filename_to_uri(path, None).map_err(|err| err.to_string())?;
    let subtitles = sidecar_subtitle(path);
    let result = start(engine, uri.as_str(), path.to_owned(), resume, subtitles);
    if let Err(reason) = &result {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        engine.now.message = Some(format!("{name} could not be opened: {reason}"));
    }
    if result.is_err() {
        let message = engine.now.message.clone().unwrap_or_default();
        crate::alert::error(cx, "Could not open the file", message);
    }
    cx.refresh_windows();
    result
}

/// Starts a network stream. Streams have no saved position.
pub fn open_location(cx: &mut App, location: &str) -> Result<(), String> {
    remember(cx);
    let Some(engine) = engine_mut(cx) else {
        return Err("playback is unavailable".into());
    };
    start(engine, location, PathBuf::from(location), None, None)?;
    cx.refresh_windows();
    Ok(())
}

/// A subtitle file next to a video with the same name, if the settings load them.
fn sidecar_subtitle(path: &Path) -> Option<String> {
    if !crate::prefs::load()
        .unwrap_or_default()
        .options
        .subtitle_autoload
    {
        return None;
    }
    ["srt", "ass", "ssa", "sub", "vtt"].iter().find_map(|ext| {
        let candidate = path.with_extension(ext);
        candidate
            .exists()
            .then(|| gst::glib::filename_to_uri(&candidate, None).ok())
            .flatten()
            .map(|uri| uri.to_string())
    })
}

/// Hands media to the player and starts it. `resume` is applied once it plays.
fn start(
    engine: &mut Engine,
    uri: &str,
    current: PathBuf,
    resume: Option<i64>,
    subtitles: Option<String>,
) -> Result<(), String> {
    let playbin = &engine.playbin;
    playbin
        .set_state(gst::State::Ready)
        .map_err(|err| err.to_string())?;
    playbin.set_property("uri", uri);
    playbin.set_property("suburi", subtitles.unwrap_or_default().as_str());
    engine.rate = f64::from(crate::prefs::default_rate());

    let target = if crate::prefs::start_playing() {
        gst::State::Playing
    } else {
        gst::State::Paused
    };
    playbin.set_state(target).map_err(|err| err.to_string())?;

    engine.now.message = None;
    engine.now.current = Some(current);
    engine.now.state = State::Opening;
    engine.now.time = 0;
    engine.now.position = 0.0;
    engine.resume_at = resume;
    engine.last_saved = 0;
    Ok(())
}

/// Plays if paused or stopped, and pauses if playing.
pub fn toggle_play(cx: &mut App) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    match engine.now.state {
        State::Playing | State::Opening | State::Buffering => {
            let _ = engine.playbin.set_state(gst::State::Paused);
            engine.now.state = State::Paused;
        }
        State::Paused => {
            let _ = engine.playbin.set_state(gst::State::Playing);
            engine.now.state = State::Opening;
        }
        _ if engine.now.current.is_some() => {
            let _ = engine.playbin.set_state(gst::State::Playing);
            engine.now.state = State::Opening;
        }
        _ => {}
    }
    cx.refresh_windows();
}

/// Moves by `millis` from the current time, within the file.
pub fn seek_by(cx: &mut App, millis: i64) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if engine.now.current.is_none() {
        return;
    }
    let mut target = (engine.now.time.max(0) + millis).max(0);
    if engine.now.length > 0 {
        target = target.min(engine.now.length);
    }
    seek_to_ns(engine, target as u64 * 1_000_000, None);
    engine.now.time = target;
    cx.refresh_windows();
}

/// Pauses and moves one frame forward.
pub fn next_frame(cx: &mut App) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if engine.now.current.is_none() {
        return;
    }
    let _ = engine.playbin.set_state(gst::State::Paused);
    engine.now.state = State::Paused;
    let step = gst::event::Step::new(gst::format::Buffers::ONE, 1.0, true, false);
    let _ = engine.playbin.send_event(step);
    cx.refresh_windows();
}

/// Seeks to `ns` nanoseconds into the file, at `rate` if one is given.
fn seek_to_ns(engine: &Engine, ns: u64, rate: Option<f64>) {
    let flags = if engine.precise_seek {
        gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE
    } else {
        gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT
    };
    let _ = engine.playbin.seek(
        rate.unwrap_or(1.0),
        flags,
        gst::SeekType::Set,
        gst::ClockTime::from_nseconds(ns),
        gst::SeekType::None,
        gst::ClockTime::NONE,
    );
}

/// Plays from `ns` at `rate`, such as double speed.
fn seek_rate(engine: &Engine, ns: u64, rate: f64) {
    seek_to_ns(engine, ns, Some(rate));
}

/// Moves to a point through the file, from 0.0 to 1.0.
pub fn seek_to(cx: &mut App, position: f32) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if engine.now.current.is_none() {
        return;
    }
    let position = position.clamp(0.0, 1.0);
    if let Some(length) = engine.playbin.query_duration::<gst::ClockTime>() {
        let ns = (length.nseconds() as f64 * f64::from(position)) as u64;
        seek_to_ns(engine, ns, None);
    }
    engine.now.position = position;
    cx.refresh_windows();
}

/// The size a snapshot is saved at, in pixels. The chosen width is kept at the
/// video's aspect ratio. Zero for a side keeps the video's own size.
fn sized_snapshot(width: u32, video_width: u32, video_height: u32) -> (u32, u32) {
    if width == 0 {
        return (0, 0);
    }
    let height = video_height as u64 * width as u64 / video_width as u64;
    (width, (height as u32).max(1))
}

/// Saves the current picture in the user's Pictures folder, in the format and at
/// the size the settings choose, and returns where it went.
pub fn take_snapshot(cx: &mut App) -> Result<PathBuf, String> {
    let Some(engine) = engine_mut(cx) else {
        return Err("playback is unavailable".into());
    };
    let (video_width, video_height, mut bgra) = {
        let mut slot = engine
            .frames
            .lock()
            .map_err(|_| "no picture to save yet".to_string())?;
        if slot.width == 0 {
            return Err("no picture to save yet".into());
        }
        // The slot's pixels are moved into the window each frame, so a snapshot
        // uses the frame the window is drawing.
        let pixels = match engine.frame.as_ref().and_then(|image| image.as_bytes(0)) {
            Some(bytes) => bytes.to_vec(),
            None => slot.pixels.take().ok_or("no picture to save yet")?,
        };
        (slot.width, slot.height, pixels)
    };

    let (width, height) = sized_snapshot(
        crate::prefs::snapshot_width(),
        video_width.max(1),
        video_height.max(1),
    );
    let folder = crate::prefs::snapshot_folder();
    std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let extension = crate::prefs::snapshot_extension();
    let prefix = crate::prefs::snapshot_prefix();
    let name = if crate::prefs::number_snapshots() {
        let number = next_snapshot_number(&folder, &prefix, extension);
        format!("{prefix}-{number:03}.{extension}")
    } else {
        format!("{prefix}-{stamp}.{extension}")
    };
    let path = folder.join(name);

    // The picture is BGRA; the image crate saves RGBA.
    for pixel in bgra.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let mut picture = image::RgbaImage::from_raw(video_width, video_height, bgra)
        .ok_or("the picture has the wrong size")?;
    if (width, height) != (0, 0) && (width, height) != (video_width, video_height) {
        picture = image::imageops::resize(
            &picture,
            width,
            height,
            image::imageops::FilterType::Triangle,
        );
    }
    let saved = if extension == "jpg" {
        image::DynamicImage::ImageRgba8(picture)
            .to_rgb8()
            .save(&path)
    } else {
        picture.save(&path)
    };
    saved.map_err(|err| err.to_string())?;

    if crate::prefs::preview_snapshots() {
        crate::preview::open(cx, path.clone());
    }
    Ok(path)
}

/// The number after the highest `<prefix>-NNN.<extension>` in the folder, or 1.
fn next_snapshot_number(folder: &Path, prefix: &str, extension: &str) -> u32 {
    let highest = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let number = name
                .to_str()?
                .strip_prefix(prefix)?
                .strip_prefix('-')?
                .strip_suffix(extension)?
                .strip_suffix('.')?;
            number.parse::<u32>().ok()
        })
        .max()
        .unwrap_or(0);
    highest + 1
}

/// The current file's tracks. Empty when nothing is loaded.
pub fn tracks(cx: &App) -> Tracks {
    let Some(engine) = cx.try_global::<Engine>() else {
        return Tracks::default();
    };
    let playbin = &engine.playbin;
    let audio_count = playbin.property::<i32>("n-audio").max(0);
    let text_count = playbin.property::<i32>("n-text").max(0);
    let audio = (0..audio_count)
        .map(|index| Track {
            id: index,
            name: stream_name(playbin, "get-audio-tags", index, "Audio"),
        })
        .collect();
    let mut subtitles = vec![Track {
        id: -1,
        name: "Disable".into(),
    }];
    subtitles.extend((0..text_count).map(|index| Track {
        id: index,
        name: stream_name(playbin, "get-text-tags", index, "Subtitles"),
    }));
    Tracks {
        audio,
        audio_current: playbin.property::<i32>("current-audio").max(0),
        subtitles,
        subtitle_current: if play_flags(playbin) & PLAY_FLAG_TEXT == 0 {
            -1
        } else {
            playbin.property::<i32>("current-text").max(0)
        },
    }
}

/// A stream's name from its language, or "Kind N" when GStreamer has none.
fn stream_name(playbin: &gst::Element, signal: &str, index: i32, kind: &str) -> String {
    let tags = playbin.emit_by_name::<Option<gst::TagList>>(signal, &[&index]);
    tags.as_ref()
        .and_then(|tags| tags.get::<gst::tags::LanguageName>())
        .map(|name| name.get().to_string())
        .unwrap_or_else(|| format!("{kind} {}", index + 1))
}

pub fn set_audio_track(cx: &mut App, id: i32) {
    if let Some(engine) = engine_mut(cx) {
        set_play_flags(&engine.playbin, PLAY_FLAG_AUDIO, id >= 0);
        if id >= 0 {
            engine.playbin.set_property("current-audio", id);
        }
    }
    cx.refresh_windows();
}

pub fn set_subtitle_track(cx: &mut App, id: i32) {
    if let Some(engine) = engine_mut(cx) {
        set_play_flags(&engine.playbin, PLAY_FLAG_TEXT, id >= 0);
        if id >= 0 {
            engine.playbin.set_property("current-text", id);
        }
    }
    cx.refresh_windows();
}

/// Moves to the next audio track, wrapping round to "Disable" after the last.
pub fn cycle_audio(cx: &mut App) {
    let tracks = tracks(cx);
    if let Some(next) = next_track(&tracks.audio, tracks.audio_current) {
        set_audio_track(cx, next);
    }
}

/// Moves to the next subtitle track, wrapping round to "Disable" after the last.
pub fn cycle_subtitles(cx: &mut App) {
    let tracks = tracks(cx);
    if let Some(next) = next_track(&tracks.subtitles, tracks.subtitle_current) {
        set_subtitle_track(cx, next);
    }
}

/// The id after `current` in `tracks`, wrapping round to the first.
fn next_track(tracks: &[Track], current: i32) -> Option<i32> {
    if tracks.is_empty() {
        return None;
    }
    let index = tracks
        .iter()
        .position(|track| track.id == current)
        .unwrap_or(0);
    Some(tracks[(index + 1) % tracks.len()].id)
}

/// The files queued to play, in order.
pub fn queue(cx: &App) -> Vec<PathBuf> {
    cx.try_global::<Engine>()
        .map(|engine| engine.queue.clone())
        .unwrap_or_default()
}

/// Adds the current file to the end of the queue.
pub fn add_to_queue(cx: &mut App) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if let Some(path) = engine.now.current.clone() {
        engine.queue.push(path);
    }
    cx.refresh_windows();
}

/// Plays the queued file at `index` now, and takes it off the queue.
pub fn play_queued(cx: &mut App, index: usize) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if index >= engine.queue.len() {
        return;
    }
    let path = engine.queue.remove(index);
    let _ = open(cx, &path);
}

/// Starts what follows a file that has ended: the first queued file, or else
/// the next file in the media folder.
fn advance(cx: &mut App) {
    // Stop after each item leaves the file where it ended.
    if crate::prefs::stop_after_each() {
        return;
    }
    // Repeat one plays the same file again.
    if crate::prefs::repeat() == 1
        && let Some(path) = snapshot(cx).current
    {
        let _ = open(cx, &path);
        return;
    }
    let queued = engine_mut(cx).and_then(|engine| {
        if engine.queue.is_empty() {
            None
        } else {
            Some(engine.queue.remove(0))
        }
    });
    match queued {
        Some(path) => {
            let _ = open(cx, &path);
        }
        None => {
            // Shuffle picks another file at random; otherwise the next file in the folder plays.
            let moved = if crate::prefs::shuffle() {
                step_random(cx)
            } else {
                step(cx, 1)
            };
            // Repeat all goes back to the first file of the folder at its end.
            if !moved && crate::prefs::repeat() == 2 {
                let first = media::library(cx)
                    .entries
                    .iter()
                    .find(|entry| !entry.is_dir)
                    .map(|entry| entry.path.clone());
                if let Some(path) = first {
                    let _ = open(cx, &path);
                }
            }
        }
    }
}

/// The equalizer's sliders: the preamp first, then each band.
pub fn bands(cx: &App) -> Vec<Band> {
    let Some(engine) = cx.try_global::<Engine>() else {
        return Vec::new();
    };
    let mut bands = vec![Band {
        label: "Preamp".into(),
        gain: engine.preamp_db,
    }];
    for (index, hz) in BAND_HZ.iter().enumerate() {
        bands.push(Band {
            label: frequency_label(*hz),
            gain: engine.band_db[index],
        });
    }
    bands
}

/// Where slider `index` (0 is the preamp) was last painted.
pub fn band_bounds(cx: &App, index: usize) -> Option<BandBounds> {
    cx.try_global::<Engine>()?.band_bounds.get(index).cloned()
}

/// Sets slider `index` (0 is the preamp) to `decibels`, and applies the equalizer.
pub fn set_band(cx: &mut App, index: usize, decibels: f32) {
    let decibels = decibels.clamp(-20.0, 20.0);
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if index == 0 {
        engine.preamp_db = decibels;
        // audioamplify takes a linear factor, so decibels become a ratio.
        engine
            .preamp
            .set_property("amplification", 10f32.powf(decibels / 20.0));
    } else if index <= engine.band_db.len() {
        // The ten-band equalizer's gains range from -24 to 12 dB.
        let band = decibels.clamp(-24.0, 12.0);
        engine.band_db[index - 1] = band;
        engine
            .equalizer
            .set_property(&format!("band{}", index - 1), f64::from(band));
    }
    cx.refresh_windows();
}

/// A band's label: its frequency in Hz, or in KHz from 1000 Hz up.
fn frequency_label(hz: f32) -> String {
    if hz >= 1000.0 {
        format!("{} KHz", (hz / 1000.0).round())
    } else {
        format!("{} Hz", hz.round())
    }
}

/// An Essential slider's position, from 0.0 to 1.0 across its range.
pub fn adjustment(cx: &App, index: usize) -> f32 {
    let Some(engine) = cx.try_global::<Engine>() else {
        return 0.0;
    };
    let (low, high) = ADJUSTMENTS[index].range();
    ((engine.adjust_values[index] - low) / (high - low)).clamp(0.0, 1.0)
}

/// Where Essential slider `index` was last painted.
pub fn adjust_bounds(cx: &App, index: usize) -> Option<BandBounds> {
    cx.try_global::<Engine>()?.adjust_bounds.get(index).cloned()
}

/// Sets an Essential slider to a position from 0.0 to 1.0 across its range.
pub fn set_adjustment(cx: &mut App, index: usize, fraction: f32) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    let (low, high) = ADJUSTMENTS[index].range();
    engine.adjust_values[index] = low + (high - low) * fraction.clamp(0.0, 1.0);
    apply_adjustments(engine);
    cx.refresh_windows();
}

/// Pushes the Essential adjustments to the picture elements.
fn apply_adjustments(engine: &Engine) {
    let value = |adjust: Adjust| {
        let index = ADJUSTMENTS.iter().position(|a| *a == adjust).unwrap_or(0);
        engine.adjust_values[index]
    };
    // videobalance: hue is -1..1 of a turn, brightness is -1..1 around 0, and
    // contrast and saturation are multipliers around 1.
    engine.balance.set_property(
        "hue",
        f64::from((value(Adjust::Hue) / 180.0).clamp(-1.0, 1.0)),
    );
    engine.balance.set_property(
        "brightness",
        f64::from((value(Adjust::Brightness) - 1.0).clamp(-1.0, 1.0)),
    );
    engine.balance.set_property(
        "contrast",
        f64::from(value(Adjust::Contrast).clamp(0.0, 2.0)),
    );
    engine.balance.set_property(
        "saturation",
        f64::from(value(Adjust::Saturation).clamp(0.0, 2.0)),
    );
    engine
        .gamma
        .set_property("gamma", f64::from(value(Adjust::Gamma).clamp(0.01, 10.0)));
}

/// The audio delay (`subtitles` false) or subtitle delay, in seconds.
pub fn delay_seconds(cx: &App, subtitles: bool) -> f32 {
    let Some(engine) = cx.try_global::<Engine>() else {
        return 0.0;
    };
    let property = if subtitles {
        "text-offset"
    } else {
        "av-offset"
    };
    engine.playbin.property::<i64>(property) as f32 / 1_000_000_000.0
}

/// Sets the audio or subtitle delay, in seconds, from -10 to 10. The audio delay
/// shifts audio against the picture, since GStreamer has no audio-only delay.
pub fn set_delay_seconds(cx: &mut App, subtitles: bool, seconds: f32) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    let ns = (seconds.clamp(-10.0, 10.0) * 1_000_000_000.0).round() as i64;
    let property = if subtitles {
        "text-offset"
    } else {
        "av-offset"
    };
    engine.playbin.set_property(property, ns);
    cx.refresh_windows();
}

/// Where a delay slider was last painted: audio, then subtitles.
pub fn delay_bounds(cx: &App, subtitles: bool) -> Option<BandBounds> {
    cx.try_global::<Engine>()?
        .delay_bounds
        .get(subtitles as usize)
        .cloned()
}

/// Puts every Essential adjustment back to its neutral value.
pub fn reset_adjustments(cx: &mut App) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    engine.adjust_values = ADJUSTMENTS.map(Adjust::default_value);
    apply_adjustments(engine);
    cx.refresh_windows();
}

/// Loads a subtitle file for the current file and shows it, from the same place
/// in the video.
pub fn add_subtitle(cx: &mut App, path: &Path) -> Result<(), String> {
    let Some(engine) = engine_mut(cx) else {
        return Err("playback is unavailable".into());
    };
    if engine.now.current.is_none() {
        return Err("open a video before adding subtitles".into());
    }
    let uri = gst::glib::filename_to_uri(path, None).map_err(|err| err.to_string())?;
    let time = engine.playbin.query_position::<gst::ClockTime>();
    engine
        .playbin
        .set_state(gst::State::Ready)
        .map_err(|err| err.to_string())?;
    engine.playbin.set_property("suburi", uri.as_str());
    set_play_flags(&engine.playbin, PLAY_FLAG_TEXT, true);
    engine
        .playbin
        .set_state(gst::State::Paused)
        .map_err(|err| err.to_string())?;
    if let Some(time) = time {
        seek_to_ns(engine, time.nseconds(), None);
    }
    engine.now.state = State::Paused;
    cx.refresh_windows();
    Ok(())
}

/// Sets the volume from 0 to 200, where above 100 boosts the sound.
pub fn set_volume(cx: &mut App, percent: i32) {
    let percent = percent.clamp(0, crate::prefs::max_volume());
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    engine
        .playbin
        .set_property("volume", f64::from(percent) / 100.0);
    engine.now.volume = percent;
    cx.refresh_windows();
}

pub fn set_muted(cx: &mut App, muted: bool) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    engine.playbin.set_property("mute", muted);
    engine.now.muted = muted;
    cx.refresh_windows();
}

/// Stops playback and forgets the file.
pub fn stop(cx: &mut App) {
    remember(cx);
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    let _ = engine.playbin.set_state(gst::State::Null);
    engine.retired.extend(engine.frame.take());
    engine.now = Snapshot {
        volume: engine.now.volume,
        muted: engine.now.muted,
        ..Snapshot::default()
    };
    crate::screensaver::set_playing(false);
    cx.refresh_windows();
}

/// Moves to the previous (`delta` -1) or next (`delta` 1) video in the media
/// folder, and starts it. Returns whether there was one to move to.
pub fn step(cx: &mut App, delta: isize) -> bool {
    let current = snapshot(cx).current;
    let files = media::videos(cx);

    // A stream, or a file outside the media folder, has no neighbours.
    let next = match current {
        None if delta > 0 => 0,
        None => files.len() as isize - 1,
        Some(path) => match files.iter().position(|file| *file == path) {
            Some(index) => index as isize + delta,
            None => return false,
        },
    };
    if next < 0 || next >= files.len() as isize {
        return false;
    }
    open(cx, &files[next as usize]).is_ok()
}

/// Opens a random video from the media folder other than the current one.
/// Returns whether there was one to open.
fn step_random(cx: &mut App) -> bool {
    let current = snapshot(cx).current;
    let others: Vec<PathBuf> = media::videos(cx)
        .into_iter()
        .filter(|file| Some(file) != current.as_ref())
        .collect();
    if others.is_empty() {
        return false;
    }
    use std::hash::{BuildHasher, Hasher};
    // A hasher's seed is random for each new one, which is enough for a shuffle.
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u8(0);
    let index = hasher.finish() as usize % others.len();
    open(cx, &others[index]).is_ok()
}

/// The playbin's flags, as GStreamer's bit set.
fn play_flags(playbin: &gst::Element) -> u32 {
    playbin.property_value("flags").get::<u32>().unwrap_or(0)
}

/// Switches one of the playbin's flags on or off, such as audio or text.
fn set_play_flags(playbin: &gst::Element, flag: u32, on: bool) {
    let flags = play_flags(playbin);
    let flags = if on { flags | flag } else { flags & !flag };
    if let Some(value) = playbin
        .find_property("flags")
        .and_then(|spec| gst::glib::FlagsClass::with_type(spec.value_type()))
        .and_then(|class| class.to_value(flags))
    {
        playbin.set_property_from_value("flags", &value);
    }
}

/// The Essential adjustments, in the order of the Essential section.
const ADJUSTMENTS: [Adjust; 5] = [
    Adjust::Hue,
    Adjust::Brightness,
    Adjust::Contrast,
    Adjust::Saturation,
    Adjust::Gamma,
];

#[derive(Clone, Copy, PartialEq)]
enum Adjust {
    Hue,
    Brightness,
    Contrast,
    Saturation,
    Gamma,
}

impl Adjust {
    /// The smallest and largest value the picture takes.
    fn range(self) -> (f32, f32) {
        match self {
            Adjust::Hue => (-180.0, 180.0),
            Adjust::Brightness => (0.0, 2.0),
            Adjust::Contrast => (0.0, 2.0),
            Adjust::Saturation => (0.0, 3.0),
            Adjust::Gamma => (0.0, 10.0),
        }
    }

    /// The value that leaves the picture unchanged.
    fn default_value(self) -> f32 {
        match self {
            Adjust::Hue => 0.0,
            Adjust::Brightness | Adjust::Contrast | Adjust::Saturation | Adjust::Gamma => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{next_snapshot_number, sized_snapshot};

    #[test]
    fn a_chosen_width_keeps_the_video_aspect_ratio() {
        // 1920x1080 at 640 wide is 360 high.
        assert_eq!(sized_snapshot(640, 1920, 1080), (640, 360));
        // A width of zero keeps the video's own size.
        assert_eq!(sized_snapshot(0, 1920, 1080), (0, 0));
        // Never a zero height, even for a very wide, very short picture.
        assert_eq!(sized_snapshot(1280, 10000, 1), (1280, 1));
    }

    #[test]
    fn snapshots_count_on_from_the_highest_number() {
        let folder = std::env::temp_dir().join(format!("jlc-snapshot-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(next_snapshot_number(&folder, "snapshot", "png"), 1);
        for name in [
            "snapshot-001.png",
            "snapshot-007.png",
            "notes.txt",
            "snapshot-x.png",
            "snapshot-020.jpg",
            "trip-090.png",
        ] {
            std::fs::write(folder.join(name), b"").unwrap();
        }
        assert_eq!(next_snapshot_number(&folder, "snapshot", "png"), 8);
        assert_eq!(next_snapshot_number(&folder, "snapshot", "jpg"), 21);
        assert_eq!(next_snapshot_number(&folder, "trip", "png"), 91);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
