//! The media engine: libVLC, loaded at startup, and the one player the app uses.
//!
//! libVLC is looked for next to the exe first, where a release build ships it.
//! In development it falls back to an installed VLC, so `cargo run` works
//! without copying files around.
//!
//! The UI reads [`Snapshot`] and calls the commands here. A timer calls
//! [`pump`] a few times a second, which applies the player's events to the
//! snapshot and redraws the windows.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{App, AsyncApp, Bounds, Global, Pixels, RenderImage};
use libvlc::{Event, Instance, Media, Player, State, Track, VideoFrame};

use crate::{media, progress};

/// The libVLC library's file name on this platform.
#[cfg(windows)]
const LIBVLC_NAME: &str = "libvlc.dll";
#[cfg(target_os = "macos")]
const LIBVLC_NAME: &str = "libvlc.dylib";
#[cfg(all(unix, not(target_os = "macos")))]
const LIBVLC_NAME: &str = "libvlc.so.5";

/// Where a development build finds an installed VLC on Windows.
#[cfg(windows)]
const INSTALLED_VLC_DLL: &str = r"C:\Program Files\VideoLAN\VLC\libvlc.dll";

/// How often the player's events and video frames are applied to the UI. About
/// one frame at 60 Hz, so video isn't held back by the timer.
const PUMP_INTERVAL: Duration = Duration::from_millis(16);

/// How often the playing position is saved, in milliseconds.
const SAVE_INTERVAL_MS: i64 = 5_000;

/// A video resumes from its saved position only past this point.
const RESUME_MIN_MS: i64 = 5_000;

/// The volume a new player starts at, as a percentage.
const START_VOLUME: i32 = 50;

pub const SKIP_SEEK: i64 = 15_000;

pub struct Engine {
    instance: Instance,
    player: Player,
    now: Snapshot,
    /// The video frame to draw now.
    frame: Option<Arc<RenderImage>>,
    /// Frames replaced or stopped. The window that drew them drops them.
    retired: Vec<Arc<RenderImage>>,
    /// Where the current video resumes once it starts playing.
    resume_at: Option<i64>,
    /// The position last saved for the current video, in milliseconds.
    last_saved: i64,
    /// Files queued to play after the current one, first to last.
    queue: Vec<PathBuf>,
    /// The equalizer applied to the player's audio.
    equalizer: libvlc::Equalizer,
    /// The centre frequency of each band, in Hz.
    band_hz: Vec<f32>,
    /// Where each slider was last painted: the preamp, then each band.
    band_bounds: Vec<BandBounds>,
    /// Where each Essential slider was last painted, in the order of `ADJUSTMENTS`.
    adjust_bounds: Vec<BandBounds>,
    /// Where the audio and subtitle delay sliders were last painted: audio, then subtitles.
    delay_bounds: Vec<BandBounds>,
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

/// The playback values the UI shows. Each command updates it straight away,
/// and the player's events correct it.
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

/// Why libVLC could not start, kept so the player can say so.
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

/// The engine, or nothing if libVLC didn't load. Commands do nothing without it.
fn engine_mut(cx: &mut App) -> Option<&mut Engine> {
    cx.has_global::<Engine>().then(|| cx.global_mut::<Engine>())
}

/// Loads libVLC and creates the player. Call once at startup.
pub fn init(cx: &mut App) -> Result<(), String> {
    let dll = find_libvlc().ok_or_else(|| {
        format!("{LIBVLC_NAME} was not found next to the app or in the VLC install")
    })?;

    let lib = libvlc::load(&dll).map_err(|err| err.to_string())?;
    // Hardware decoding (D3D11VA) failed to get frame buffers on the test
    // machine, so decoding runs in software until that is investigated.
    // The hardware decoding switch is a Windows (Direct3D) option.
    let mut options = vec!["--no-video-title-show"];
    if cfg!(windows) {
        options.push("--avcodec-hw=none");
    }
    let saved = crate::prefs::load().unwrap_or_default();
    let instance_args = crate::options::instance_args(&saved.options);
    options.extend(instance_args.iter().map(String::as_str));
    let instance = Instance::new(&lib, &options).map_err(|err| err.to_string())?;
    let player = Player::new(&instance).map_err(|err| err.to_string())?;
    player
        .set_volume(START_VOLUME)
        .map_err(|err| err.to_string())?;
    let equalizer = libvlc::Equalizer::flat(&lib).map_err(|err| err.to_string())?;
    player
        .set_equalizer(&equalizer)
        .map_err(|err| err.to_string())?;
    let band_hz = libvlc::band_frequencies(&lib);
    let band_bounds = (0..=band_hz.len())
        .map(|_| Rc::new(Cell::new(None)))
        .collect();
    player.enable_adjust();
    let delay_bounds = (0..2).map(|_| Rc::new(Cell::new(None))).collect();
    let adjust_bounds = (0..libvlc::ADJUSTMENTS.len())
        .map(|_| Rc::new(Cell::new(None)))
        .collect();

    cx.set_global(Engine {
        instance,
        player,
        now: Snapshot::default(),
        frame: None,
        retired: Vec::new(),
        resume_at: None,
        last_saved: 0,
        queue: Vec::new(),
        equalizer,
        band_hz,
        band_bounds,
        adjust_bounds,
        delay_bounds,
    });
    Ok(())
}

/// Starts the playback engine again, so options it starts with take effect. The
/// file that was playing starts again from where it was.
pub fn restart(cx: &mut App) {
    let current = snapshot(cx).current;
    if let Some(engine) = cx.try_global::<Engine>() {
        engine.player.stop();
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
            if cx.update(pump).is_err() {
                break;
            }
        }
    })
    .detach();
}

/// The bundled library if it exists, else the installed VLC on Windows. Elsewhere
/// the system's library paths are searched by name.
fn find_libvlc() -> Option<PathBuf> {
    let bundled = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(LIBVLC_NAME)));
    if let Some(bundled) = bundled.filter(|path| path.exists()) {
        return Some(bundled);
    }

    #[cfg(windows)]
    {
        let installed = Path::new(INSTALLED_VLC_DLL);
        installed.exists().then(|| installed.to_path_buf())
    }
    #[cfg(not(windows))]
    {
        Some(PathBuf::from(LIBVLC_NAME))
    }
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

/// Applies the events and video frames the player has produced since the last
/// call. When playback reaches the end of a file, the next file starts.
pub fn pump(cx: &mut App) {
    let Some(engine) = cx.try_global::<Engine>() else {
        return;
    };
    let events: Vec<Event> = engine.player.events().try_iter().collect();
    let video = engine.player.video().take_latest();
    if events.is_empty() && video.is_none() {
        return;
    }

    let mut ended = false;
    let mut errored = false;
    let started = events.iter().any(|event| matches!(event, Event::Playing));
    let timed = events
        .iter()
        .any(|event| matches!(event, Event::TimeChanged(_)));
    {
        let engine = cx.global_mut::<Engine>();
        if let Some(frame) = video.and_then(render_image) {
            engine.retired.extend(engine.frame.replace(frame));
        }
        for event in events {
            let now = &mut engine.now;
            match event {
                Event::Opening => now.state = State::Opening,
                // libVLC reports buffering while a file plays too. Only a cache that
                // is still filling counts as buffering; once it is full the player
                // is back to playing, or paused if it was paused.
                Event::Buffering(progress) => {
                    if progress < 1.0 {
                        now.state = State::Buffering;
                    } else if now.state == State::Buffering {
                        now.state = if engine.player.is_playing() {
                            State::Playing
                        } else {
                            State::Paused
                        };
                    }
                }
                Event::Playing => {
                    now.state = State::Playing;
                    crate::screensaver::set_playing(true);
                }
                Event::Paused => {
                    now.state = State::Paused;
                    crate::screensaver::set_playing(false);
                }
                Event::Stopped => {
                    now.state = State::Stopped;
                    crate::screensaver::set_playing(false);
                }
                Event::EndReached => {
                    now.state = State::Ended;
                    crate::screensaver::set_playing(false);
                    ended = true;
                }
                Event::EncounteredError => {
                    errored = true;
                    now.state = State::Error;
                    crate::screensaver::set_playing(false);
                    now.message = Some("This file could not be played.".into());
                }
                Event::TimeChanged(ms) => now.time = ms,
                Event::PositionChanged(position) => now.position = position,
                Event::LengthChanged(ms) => now.length = ms,
                Event::Muted(muted) => now.muted = muted,
                Event::VolumeChanged(volume) => now.volume = (volume * 100.0).round() as i32,
            }
        }
        // A video resumes where it was left, once it is playing.
        if started && let Some(ms) = engine.resume_at.take() {
            engine.player.set_time(ms);
        }
    }

    let last_saved = cx
        .try_global::<Engine>()
        .map_or(0, |engine| engine.last_saved);
    if timed && snapshot(cx).time - last_saved >= SAVE_INTERVAL_MS {
        remember(cx);
    }
    if errored {
        crate::alert::error(
            cx,
            "Playback failed",
            "This file could not be played.".into(),
        );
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

/// Wraps a decoded frame for gpui. Its pixels are BGRA, which gpui draws.
fn render_image(frame: VideoFrame) -> Option<Arc<RenderImage>> {
    let pixels = image::RgbaImage::from_raw(frame.width, frame.height, frame.pixels)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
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
    let result = Media::from_path(&engine.instance, path)
        .map_err(|err| err.to_string())
        .and_then(|media| start(engine, &media, path.to_owned(), resume));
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
    let media = Media::from_location(&engine.instance, location).map_err(|err| err.to_string())?;
    start(engine, &media, PathBuf::from(location), None)?;
    cx.refresh_windows();
    Ok(())
}

/// Hands media to the player and starts it. `resume` is applied once it plays.
fn start(
    engine: &mut Engine,
    media: &Media,
    current: PathBuf,
    resume: Option<i64>,
) -> Result<(), String> {
    engine.player.set_media(media);
    engine.player.play().map_err(|err| err.to_string())?;
    engine.player.set_rate(crate::prefs::default_rate());
    if !crate::prefs::start_playing() {
        engine.player.set_paused(true);
    }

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
    match engine.player.state() {
        State::Playing | State::Opening | State::Buffering => engine.player.set_paused(true),
        State::Paused => engine.player.set_paused(false),
        _ if engine.now.current.is_some() => {
            // Errors here leave the player stopped; the state event shows why.
            let _ = engine.player.play();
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
    let mut target = (engine.player.time() + millis).max(0);
    if engine.player.length() > 0 {
        target = target.min(engine.player.length());
    }
    engine.player.set_time(target);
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
    engine.player.set_paused(true);
    engine.player.next_frame();
    cx.refresh_windows();
}

/// The size a snapshot is saved at, in pixels. The chosen width is kept at the
/// video's aspect ratio. Zero for a side keeps the video's own size.
fn snapshot_size(cx: &App) -> (u32, u32) {
    let Some(image) = frame(cx) else {
        return (0, 0);
    };
    let video = image.size(0);
    sized_snapshot(
        crate::prefs::snapshot_width(),
        video.width.0.max(1) as u32,
        video.height.0.max(1) as u32,
    )
}

/// The snapshot size for a chosen width, with the height from the video's aspect
/// ratio. A width of zero means the video's own size.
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
    let (width, height) = snapshot_size(cx);
    let Some(engine) = engine_mut(cx) else {
        return Err("playback is unavailable".into());
    };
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
    engine
        .player
        .take_snapshot_sized(&path, width, height)
        .map_err(|err| err.to_string())?;
    if extension == "jpg" {
        // libVLC writes PNG data even under a .jpg name, so the picture is decoded
        // from its bytes and saved again as a JPEG.
        let picture = image::ImageReader::open(&path)
            .map_err(|err| err.to_string())?
            .with_guessed_format()
            .map_err(|err| err.to_string())?
            .decode()
            .map_err(|err| err.to_string())?;
        picture
            .save_with_format(&path, image::ImageFormat::Jpeg)
            .map_err(|err| err.to_string())?;
    }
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

/// The audio and subtitle tracks of the current file, and which are playing.
#[derive(Default)]
pub struct Tracks {
    pub audio: Vec<Track>,
    pub audio_current: i32,
    pub subtitles: Vec<Track>,
    pub subtitle_current: i32,
}

/// The current file's tracks. Empty when nothing is loaded.
pub fn tracks(cx: &App) -> Tracks {
    let Some(engine) = cx.try_global::<Engine>() else {
        return Tracks::default();
    };
    Tracks {
        audio: engine.player.audio_tracks(),
        audio_current: engine.player.audio_track(),
        subtitles: engine.player.subtitle_tracks(),
        subtitle_current: engine.player.subtitle_track(),
    }
}

pub fn set_audio_track(cx: &mut App, id: i32) {
    if let Some(engine) = engine_mut(cx) {
        let _ = engine.player.set_audio_track(id);
    }
    cx.refresh_windows();
}

pub fn set_subtitle_track(cx: &mut App, id: i32) {
    if let Some(engine) = engine_mut(cx) {
        let _ = engine.player.set_subtitle_track(id);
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
        gain: engine.equalizer.preamp(),
    }];
    for (index, hz) in engine.band_hz.iter().enumerate() {
        bands.push(Band {
            label: frequency_label(*hz),
            gain: engine.equalizer.amp(index as u32),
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
    let applied = if index == 0 {
        engine.equalizer.set_preamp(decibels)
    } else {
        engine.equalizer.set_amp((index - 1) as u32, decibels)
    };
    if applied.is_ok() {
        let _ = engine.player.set_equalizer(&engine.equalizer);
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
    let adjust = libvlc::ADJUSTMENTS[index];
    let (low, high) = adjust.range();
    ((engine.player.adjust(adjust) - low) / (high - low)).clamp(0.0, 1.0)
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
    let adjust = libvlc::ADJUSTMENTS[index];
    let (low, high) = adjust.range();
    engine
        .player
        .set_adjust(adjust, low + (high - low) * fraction.clamp(0.0, 1.0));
    cx.refresh_windows();
}

/// The audio delay (`subtitles` false) or subtitle delay, in seconds.
pub fn delay_seconds(cx: &App, subtitles: bool) -> f32 {
    let Some(engine) = cx.try_global::<Engine>() else {
        return 0.0;
    };
    let micros = if subtitles {
        engine.player.subtitle_delay()
    } else {
        engine.player.audio_delay()
    };
    micros as f32 / 1_000_000.0
}

/// Sets the audio or subtitle delay, in seconds, from -10 to 10.
pub fn set_delay_seconds(cx: &mut App, subtitles: bool, seconds: f32) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    let micros = (seconds.clamp(-10.0, 10.0) * 1_000_000.0).round() as i64;
    if subtitles {
        engine.player.set_subtitle_delay(micros);
    } else {
        engine.player.set_audio_delay(micros);
    }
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
    for adjust in libvlc::ADJUSTMENTS {
        engine.player.set_adjust(adjust, adjust.default_value());
    }
    cx.refresh_windows();
}

/// Loads a subtitle file for the current file and shows it.
pub fn add_subtitle(cx: &mut App, path: &Path) -> Result<(), String> {
    let Some(engine) = engine_mut(cx) else {
        return Err("playback is unavailable".into());
    };
    if engine.now.current.is_none() {
        return Err("open a video before adding subtitles".into());
    }
    engine
        .player
        .add_subtitle(path)
        .map_err(|err| err.to_string())?;
    cx.refresh_windows();
    Ok(())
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
    engine.player.set_position(position);
    engine.now.position = position;
    cx.refresh_windows();
}

/// Sets the volume from 0 to 200, where above 100 boosts the sound.
pub fn set_volume(cx: &mut App, percent: i32) {
    let percent = percent.clamp(0, crate::prefs::max_volume());
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    if engine.player.set_volume(percent).is_ok() {
        engine.now.volume = percent;
    }
    cx.refresh_windows();
}

pub fn set_muted(cx: &mut App, muted: bool) {
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    engine.player.set_muted(muted);
    engine.now.muted = muted;
    cx.refresh_windows();
}

/// Stops playback and forgets the file.
pub fn stop(cx: &mut App) {
    remember(cx);
    let Some(engine) = engine_mut(cx) else {
        return;
    };
    engine.player.stop();
    engine.retired.extend(engine.frame.take());
    engine.now = Snapshot {
        volume: engine.now.volume,
        muted: engine.now.muted,
        ..Snapshot::default()
    };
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
