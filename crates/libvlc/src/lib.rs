//! A safe wrapper over libVLC 3.0, the media engine behind the player.
//!
//! The types here own their libVLC handles: an [`Instance`] releases its
//! libVLC instance when the last clone drops, and a [`Player`] or [`Media`]
//! releases its handle on drop. Everything the app needs goes through these
//! types, so a move to libVLC 4.0 changes this crate and nothing above it.
//!
//! libVLC calls event callbacks on its own threads. Those callbacks only
//! send the event on a channel. They never call back into libVLC, because
//! stop and release from inside a callback can deadlock.

use std::{
    ffi::{CStr, CString, c_char, c_int, c_uint, c_void},
    fmt,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    ptr::{self, NonNull},
    sync::{Arc, Mutex, mpsc},
};

use libvlc_sys::{self as sys, LibVlc};

/// The loaded libVLC functions. Shared by every instance, player and media.
pub type Lib = Arc<LibVlc>;

#[derive(Debug)]
pub enum Error {
    /// `libvlc.dll` or one of its functions could not be loaded.
    Load(String),
    /// libVLC refused a call. The text says which one.
    Call(&'static str),
    /// libVLC can't open this path, for example because it isn't UTF-8.
    Path(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Load(reason) => write!(f, "could not load libVLC: {reason}"),
            Error::Call(what) => write!(f, "libVLC: {what}"),
            Error::Path(path) => write!(f, "libVLC cannot open {}", path.display()),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Loads libVLC from `dll`.
///
/// `libvlc.dll` loads `libvlccore.dll` from the search path, so its folder is
/// put first on `PATH`. Call this once at startup, before any other thread
/// starts, because changing the environment is not safe while threads run.
pub fn load(dll: &Path) -> Result<Lib> {
    #[cfg(windows)]
    prepend_search_path(dll);

    // SAFETY: libvlc_* functions are only called through the loaded table.
    let lib = unsafe { LibVlc::new(dll) }.map_err(|err| Error::Load(err.to_string()))?;
    Ok(Arc::new(lib))
}

/// Puts the library's folder first on the Windows search path. Other systems
/// find the library through their own library paths.
#[cfg(windows)]
fn prepend_search_path(dll: &Path) {
    if let Some(dir) = dll.parent() {
        let mut path = dir.as_os_str().to_owned();
        if let Some(rest) = std::env::var_os("PATH") {
            path.push(";");
            path.push(rest);
        }
        // SAFETY: called once at startup, before any other thread runs.
        unsafe { std::env::set_var("PATH", path) };
    }
}

struct InstanceInner {
    lib: Lib,
    ptr: NonNull<sys::libvlc_instance_t>,
}

// SAFETY: libVLC instances accept calls from any thread. The callbacks run on
// libVLC's threads, but they only send events, never touch the instance.
unsafe impl Send for InstanceInner {}
unsafe impl Sync for InstanceInner {}

impl Drop for InstanceInner {
    fn drop(&mut self) {
        // SAFETY: the pointer came from libvlc_new and is released exactly once.
        unsafe { self.lib.libvlc_release(self.ptr.as_ptr()) };
    }
}

/// A libVLC instance. Cloning shares it; it is released after the last clone
/// and every player and media made from it are dropped.
#[derive(Clone)]
pub struct Instance(Arc<InstanceInner>);

impl Instance {
    /// Creates an instance. `args` are libVLC options such as
    /// `--plugin-path=...`, or `--no-video-title-show`.
    pub fn new(lib: &Lib, args: &[&str]) -> Result<Self> {
        let args = args
            .iter()
            .map(|arg| CString::new(*arg).map_err(|_| Error::Call("option contains a NUL byte")))
            .collect::<Result<Vec<_>>>()?;
        let argv: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).collect();

        // SAFETY: argv points at `argv.len()` valid C strings for the call.
        let ptr = unsafe { lib.libvlc_new(argv.len() as c_int, argv.as_ptr()) };
        let ptr = NonNull::new(ptr).ok_or(Error::Call("libvlc_new failed"))?;
        Ok(Self(Arc::new(InstanceInner {
            lib: lib.clone(),
            ptr,
        })))
    }
}

/// One media item: a file or a URL, ready to be given to a [`Player`].
pub struct Media {
    instance: Instance,
    ptr: NonNull<sys::libvlc_media_t>,
}

impl Media {
    /// Creates media for a local file. The path must be UTF-8.
    pub fn from_path(instance: &Instance, path: &Path) -> Result<Self> {
        let text = path.to_str().ok_or_else(|| Error::Path(path.to_owned()))?;
        let text = CString::new(text).map_err(|_| Error::Path(path.to_owned()))?;

        // SAFETY: both pointers are valid for the call.
        let ptr = unsafe {
            instance
                .0
                .lib
                .libvlc_media_new_path(instance.0.ptr.as_ptr(), text.as_ptr())
        };
        let ptr = NonNull::new(ptr).ok_or_else(|| Error::Path(path.to_owned()))?;
        Ok(Self {
            instance: instance.clone(),
            ptr,
        })
    }
}

impl Media {
    /// Creates media for a URL or another location libVLC can open.
    pub fn from_location(instance: &Instance, location: &str) -> Result<Self> {
        let text = CString::new(location).map_err(|_| Error::Path(PathBuf::from(location)))?;

        // SAFETY: both pointers are valid for the call.
        let ptr = unsafe {
            instance
                .0
                .lib
                .libvlc_media_new_location(instance.0.ptr.as_ptr(), text.as_ptr())
        };
        let ptr = NonNull::new(ptr).ok_or_else(|| Error::Path(PathBuf::from(location)))?;
        Ok(Self {
            instance: instance.clone(),
            ptr,
        })
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        // SAFETY: the pointer came from libvlc_media_new_path and is released once.
        unsafe { self.instance.0.lib.libvlc_media_release(self.ptr.as_ptr()) };
    }
}

/// What the player is doing, as libVLC reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// A player event, forwarded from libVLC's callbacks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Opening,
    /// Buffering progress, from 0.0 to 1.0.
    Buffering(f32),
    Playing,
    Paused,
    Stopped,
    EndReached,
    EncounteredError,
    /// The current time, in milliseconds.
    TimeChanged(i64),
    /// The position through the media, from 0.0 to 1.0.
    PositionChanged(f32),
    /// The length, in milliseconds.
    LengthChanged(i64),
    Muted(bool),
    /// The volume, from 0.0 to 1.25 (libVLC's range, where 1.0 is 100%).
    VolumeChanged(f32),
}

/// One decoded video frame, as BGRA pixels with rows one after another.
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// The newest video frame a player has drawn. The UI takes it when it draws.
#[derive(Default)]
pub struct VideoOutput {
    latest: Mutex<Option<VideoFrame>>,
}

impl VideoOutput {
    /// The newest frame drawn since the last call, or none if nothing new came.
    pub fn take_latest(&self) -> Option<VideoFrame> {
        self.latest.lock().ok()?.take()
    }

    fn publish(&self, frame: VideoFrame) {
        if let Ok(mut latest) = self.latest.lock() {
            *latest = Some(frame);
        }
    }
}

/// How many picture buffers libVLC may decode into at once. The decoder needs
/// several to hold reference frames, so one is not enough.
const PICTURE_COUNT: usize = 3;

/// The picture buffers libVLC decodes into. It is boxed, and its address is
/// given to libVLC as callback data, so it lives until the callbacks are cleared.
struct VideoState {
    output: Arc<VideoOutput>,
    width: u32,
    height: u32,
    pictures: Vec<Vec<u8>>,
    /// The buffer the next lock hands out, rotating through `pictures`.
    next: usize,
}

/// libVLC asks for the format here. We ask for BGRA, which is what gpui draws,
/// and size the picture buffers to match.
unsafe extern "C" fn video_setup(
    opaque: *mut *mut c_void,
    chroma: *mut c_char,
    width: *mut c_uint,
    height: *mut c_uint,
    pitches: *mut c_uint,
    lines: *mut c_uint,
) -> c_uint {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: libVLC passes the state registered with the callbacks and
        // valid pointers to the format fields.
        unsafe {
            let state = &mut *(*opaque as *mut VideoState);
            // RV32 is BGRA in memory.
            ptr::copy_nonoverlapping(b"RV32".as_ptr(), chroma as *mut u8, 4);
            state.width = *width;
            state.height = *height;
            let pitch = state.width * 4;
            state.pictures = (0..PICTURE_COUNT)
                .map(|_| vec![0; (pitch * state.height) as usize])
                .collect();
            state.next = 0;
            *pitches = pitch;
            *lines = state.height;
        }
        PICTURE_COUNT as c_uint
    }))
    .unwrap_or(0)
}

/// Gives libVLC the next picture buffer to decode into. The identifier returned
/// is the buffer's index plus one, and comes back to the display callback.
unsafe extern "C" fn video_lock(opaque: *mut c_void, planes: *mut *mut c_void) -> *mut c_void {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: opaque is the VideoState registered with the callbacks.
        unsafe {
            let state = &mut *(opaque as *mut VideoState);
            let index = state.next;
            state.next = (index + 1) % PICTURE_COUNT;
            *planes = state.pictures[index].as_mut_ptr().cast();
            (index + 1) as *mut c_void
        }
    }))
    .unwrap_or(ptr::null_mut())
}

/// The frame is ready. Copy it out, so the buffer can take a later frame.
unsafe extern "C" fn video_display(opaque: *mut c_void, picture: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: opaque is the VideoState registered with the callbacks, and
        // picture is an identifier that video_lock returned.
        let state = unsafe { &*(opaque as *const VideoState) };
        let index = picture as usize - 1;
        state.output.publish(VideoFrame {
            width: state.width,
            height: state.height,
            pixels: state.pictures[index].clone(),
        });
    }));
}

/// A `file:///` address for a local path. Spaces and a few other characters
/// are percent-encoded, so libVLC reads the whole path.
fn file_uri(path: &Path) -> Result<String> {
    let text = path.to_str().ok_or_else(|| Error::Path(path.to_owned()))?;
    let mut uri = String::from("file:///");
    for character in text.replace('\\', "/").trim_start_matches('/').chars() {
        match character {
            ' ' => uri.push_str("%20"),
            '%' => uri.push_str("%25"),
            '#' => uri.push_str("%23"),
            '?' => uri.push_str("%3F"),
            other => uri.push(other),
        }
    }
    Ok(uri)
}

/// The events a player forwards. Each one has a libVLC event type.
const EVENT_TYPES: &[c_int] = &[
    sys::libvlc_MediaPlayerOpening,
    sys::libvlc_MediaPlayerBuffering,
    sys::libvlc_MediaPlayerPlaying,
    sys::libvlc_MediaPlayerPaused,
    sys::libvlc_MediaPlayerStopped,
    sys::libvlc_MediaPlayerEndReached,
    sys::libvlc_MediaPlayerEncounteredError,
    sys::libvlc_MediaPlayerTimeChanged,
    sys::libvlc_MediaPlayerPositionChanged,
    sys::libvlc_MediaPlayerLengthChanged,
    sys::libvlc_MediaPlayerMuted,
    sys::libvlc_MediaPlayerUnmuted,
    sys::libvlc_MediaPlayerAudioVolume,
];

/// A libVLC media player with its events. Its handle is safe to use from any
/// thread except from inside its own callbacks, which this crate never does.
pub struct Player {
    instance: Instance,
    ptr: NonNull<sys::libvlc_media_player_t>,
    /// Owned by this player. libVLC gets its address as the callback data.
    sender: *mut mpsc::Sender<Event>,
    events: mpsc::Receiver<Event>,
    video: Arc<VideoOutput>,
    /// Owned by this player. libVLC gets its address as the video callback data.
    video_state: *mut VideoState,
}

// SAFETY: libVLC handles can be used from any thread, and the sender is Send.
// Only the callbacks are restricted, and they never touch the player.
unsafe impl Send for Player {}

impl Player {
    pub fn new(instance: &Instance) -> Result<Self> {
        let lib = &instance.0.lib;
        // SAFETY: the instance pointer is alive while `instance` is held.
        let ptr = unsafe { lib.libvlc_media_player_new(instance.0.ptr.as_ptr()) };
        let ptr = NonNull::new(ptr).ok_or(Error::Call("libvlc_media_player_new failed"))?;

        let (sender, events) = mpsc::channel();
        let sender = Box::into_raw(Box::new(sender));

        // SAFETY: the player pointer is valid, and the sender lives until Drop
        // detaches the callbacks.
        unsafe {
            let manager = lib.libvlc_media_player_event_manager(ptr.as_ptr());
            for &kind in EVENT_TYPES {
                if lib.libvlc_event_attach(manager, kind, Some(on_event), sender.cast()) != 0 {
                    lib.libvlc_media_player_release(ptr.as_ptr());
                    drop(Box::from_raw(sender));
                    return Err(Error::Call("could not attach a player event"));
                }
            }
        }

        // Video is drawn into our own buffer, not a window libVLC opens.
        let video = Arc::new(VideoOutput::default());
        let video_state = Box::into_raw(Box::new(VideoState {
            output: video.clone(),
            width: 0,
            height: 0,
            pictures: Vec::new(),
            next: 0,
        }));
        // SAFETY: the state lives until Drop clears the callbacks.
        unsafe {
            lib.libvlc_video_set_format_callbacks(ptr.as_ptr(), Some(video_setup), None);
            lib.libvlc_video_set_callbacks(
                ptr.as_ptr(),
                Some(video_lock),
                None,
                Some(video_display),
                video_state.cast(),
            );
        }

        Ok(Self {
            instance: instance.clone(),
            ptr,
            sender,
            events,
            video,
            video_state,
        })
    }

    /// The events from this player, in the order libVLC sent them.
    pub fn events(&self) -> &mpsc::Receiver<Event> {
        &self.events
    }

    /// Where the player's video frames arrive.
    pub fn video(&self) -> Arc<VideoOutput> {
        self.video.clone()
    }

    fn lib(&self) -> &LibVlc {
        &self.instance.0.lib
    }

    pub fn set_media(&self, media: &Media) {
        // SAFETY: both pointers are alive. libVLC keeps its own reference.
        unsafe {
            self.lib()
                .libvlc_media_player_set_media(self.ptr.as_ptr(), media.ptr.as_ptr())
        };
    }

    pub fn play(&self) -> Result<()> {
        // SAFETY: the player pointer is alive.
        match unsafe { self.lib().libvlc_media_player_play(self.ptr.as_ptr()) } {
            0 => Ok(()),
            _ => Err(Error::Call("play failed")),
        }
    }

    /// Sets the playback speed: 1.0 is normal, 2.0 is double.
    pub fn set_rate(&self, rate: f32) {
        // SAFETY: the player pointer is alive. The result is 0 when the rate is set,
        // and it may still not apply for some protocols, so it is not checked.
        unsafe {
            self.lib()
                .libvlc_media_player_set_rate(self.ptr.as_ptr(), rate)
        };
    }

    pub fn set_paused(&self, paused: bool) {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_media_player_set_pause(self.ptr.as_ptr(), paused as c_int)
        };
    }

    pub fn stop(&self) {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_media_player_stop(self.ptr.as_ptr()) };
    }

    /// Loads a subtitle file for the current media and selects it.
    pub fn add_subtitle(&self, path: &Path) -> Result<()> {
        let uri = file_uri(path)?;
        let text = CString::new(uri).map_err(|_| Error::Path(path.to_owned()))?;
        // SAFETY: the player pointer is alive and the URI is a valid C string.
        match unsafe {
            self.lib().libvlc_media_player_add_slave(
                self.ptr.as_ptr(),
                sys::libvlc_media_slave_type_subtitle,
                text.as_ptr(),
                true,
            )
        } {
            0 => Ok(()),
            _ => Err(Error::Call("could not add the subtitle file")),
        }
    }

    /// Moves forward one frame. libVLC only does this while paused.
    pub fn next_frame(&self) {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_media_player_next_frame(self.ptr.as_ptr()) };
    }

    /// Saves the current picture to `path`, in the format its extension names.
    pub fn take_snapshot(&self, path: &Path) -> Result<()> {
        self.take_snapshot_sized(path, 0, 0)
    }

    /// Saves the current picture at `width` by `height` pixels. A zero width or
    /// height keeps the video's own size for that side.
    pub fn take_snapshot_sized(&self, path: &Path, width: u32, height: u32) -> Result<()> {
        let text = path.to_str().ok_or_else(|| Error::Path(path.to_owned()))?;
        let text = CString::new(text).map_err(|_| Error::Path(path.to_owned()))?;
        // SAFETY: the player pointer is alive and the path is a valid C string.
        match unsafe {
            self.lib().libvlc_video_take_snapshot(
                self.ptr.as_ptr(),
                0,
                text.as_ptr(),
                width,
                height,
            )
        } {
            0 => Ok(()),
            _ => Err(Error::Call("snapshot failed")),
        }
    }

    pub fn is_playing(&self) -> bool {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_media_player_is_playing(self.ptr.as_ptr()) != 0 }
    }

    pub fn state(&self) -> State {
        // SAFETY: the player pointer is alive.
        match unsafe { self.lib().libvlc_media_player_get_state(self.ptr.as_ptr()) } {
            sys::libvlc_Opening => State::Opening,
            sys::libvlc_Buffering => State::Buffering,
            sys::libvlc_Playing => State::Playing,
            sys::libvlc_Paused => State::Paused,
            sys::libvlc_Stopped => State::Stopped,
            sys::libvlc_Ended => State::Ended,
            sys::libvlc_Error => State::Error,
            _ => State::Idle,
        }
    }

    /// The current time in milliseconds. Negative when nothing is playing.
    pub fn time(&self) -> i64 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_media_player_get_time(self.ptr.as_ptr()) }
    }

    pub fn set_time(&self, millis: i64) {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_media_player_set_time(self.ptr.as_ptr(), millis)
        };
    }

    /// The length in milliseconds. Negative when it isn't known yet.
    pub fn length(&self) -> i64 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_media_player_get_length(self.ptr.as_ptr()) }
    }

    /// The position through the media, from 0.0 to 1.0.
    pub fn position(&self) -> f32 {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_media_player_get_position(self.ptr.as_ptr())
        }
    }

    pub fn set_position(&self, position: f32) {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_media_player_set_position(self.ptr.as_ptr(), position)
        };
    }

    /// The volume as a percentage, where 100 is normal. Negative when there is
    /// no audio output yet.
    pub fn volume(&self) -> i32 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_audio_get_volume(self.ptr.as_ptr()) }
    }

    pub fn set_volume(&self, percent: i32) -> Result<()> {
        // SAFETY: the player pointer is alive.
        match unsafe {
            self.lib()
                .libvlc_audio_set_volume(self.ptr.as_ptr(), percent)
        } {
            0 => Ok(()),
            _ => Err(Error::Call("set volume failed")),
        }
    }

    pub fn is_muted(&self) -> bool {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_audio_get_mute(self.ptr.as_ptr()) == 1 }
    }

    pub fn set_muted(&self, muted: bool) {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_audio_set_mute(self.ptr.as_ptr(), muted as c_int)
        };
    }
}

impl Player {
    /// The audio delay in microseconds. A positive delay plays the sound later.
    pub fn audio_delay(&self) -> i64 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_audio_get_delay(self.ptr.as_ptr()) }
    }

    pub fn set_audio_delay(&self, micros: i64) {
        // SAFETY: the player pointer is alive.
        let _ = unsafe { self.lib().libvlc_audio_set_delay(self.ptr.as_ptr(), micros) };
    }

    /// The subtitle delay in microseconds. A positive delay shows subtitles later.
    pub fn subtitle_delay(&self) -> i64 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_video_get_spu_delay(self.ptr.as_ptr()) }
    }

    pub fn set_subtitle_delay(&self, micros: i64) {
        // SAFETY: the player pointer is alive.
        let _ = unsafe {
            self.lib()
                .libvlc_video_set_spu_delay(self.ptr.as_ptr(), micros)
        };
    }
}

/// A picture adjustment libVLC applies to the video.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Adjust {
    Hue,
    Brightness,
    Contrast,
    Saturation,
    Gamma,
}

/// The adjustments the Essential section shows, in its order.
pub const ADJUSTMENTS: [Adjust; 5] = [
    Adjust::Hue,
    Adjust::Brightness,
    Adjust::Contrast,
    Adjust::Saturation,
    Adjust::Gamma,
];

impl Adjust {
    /// The smallest and largest value libVLC accepts.
    pub fn range(self) -> (f32, f32) {
        match self {
            Adjust::Hue => (-180.0, 180.0),
            Adjust::Brightness => (0.0, 2.0),
            Adjust::Contrast => (0.0, 2.0),
            Adjust::Saturation => (0.0, 3.0),
            Adjust::Gamma => (0.0, 10.0),
        }
    }

    /// The value that leaves the picture unchanged.
    pub fn default_value(self) -> f32 {
        match self {
            Adjust::Hue => 0.0,
            Adjust::Brightness | Adjust::Contrast | Adjust::Saturation | Adjust::Gamma => 1.0,
        }
    }

    fn option(self) -> u32 {
        match self {
            Adjust::Hue => sys::libvlc_adjust_Hue as u32,
            Adjust::Brightness => sys::libvlc_adjust_Brightness as u32,
            Adjust::Contrast => sys::libvlc_adjust_Contrast as u32,
            Adjust::Saturation => sys::libvlc_adjust_Saturation as u32,
            Adjust::Gamma => sys::libvlc_adjust_Gamma as u32,
        }
    }
}

impl Player {
    /// Turns on the video adjustments. libVLC ignores them until this is set.
    pub fn enable_adjust(&self) {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib().libvlc_video_set_adjust_int(
                self.ptr.as_ptr(),
                sys::libvlc_adjust_Enable as u32,
                1,
            )
        };
    }

    /// The current value of an adjustment.
    pub fn adjust(&self, adjust: Adjust) -> f32 {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_video_get_adjust_float(self.ptr.as_ptr(), adjust.option())
        }
    }

    pub fn set_adjust(&self, adjust: Adjust, value: f32) {
        // SAFETY: the player pointer is alive.
        unsafe {
            self.lib()
                .libvlc_video_set_adjust_float(self.ptr.as_ptr(), adjust.option(), value)
        };
    }
}

/// A libVLC equalizer: a preamp and the gain of each band, in decibels. A
/// player applies it once it is given to `Player::set_equalizer`, and it must
/// be given again after each change.
pub struct Equalizer {
    lib: Lib,
    ptr: NonNull<sys::libvlc_equalizer_t>,
}

impl Equalizer {
    /// A flat equalizer: the preamp and every band at 0 dB.
    pub fn flat(lib: &Lib) -> Result<Self> {
        // SAFETY: libvlc_audio_equalizer_new has no preconditions.
        let ptr = unsafe { lib.libvlc_audio_equalizer_new() };
        let ptr = NonNull::new(ptr).ok_or(Error::Call("could not create the equalizer"))?;
        Ok(Self {
            lib: lib.clone(),
            ptr,
        })
    }

    pub fn preamp(&self) -> f32 {
        // SAFETY: the equalizer pointer is alive.
        unsafe {
            self.lib
                .libvlc_audio_equalizer_get_preamp(self.ptr.as_ptr())
        }
    }

    pub fn set_preamp(&mut self, decibels: f32) -> Result<()> {
        // SAFETY: the equalizer pointer is alive.
        match unsafe {
            self.lib
                .libvlc_audio_equalizer_set_preamp(self.ptr.as_ptr(), decibels)
        } {
            0 => Ok(()),
            _ => Err(Error::Call("could not set the preamp")),
        }
    }

    /// The gain of one band, in decibels.
    pub fn amp(&self, band: u32) -> f32 {
        // SAFETY: the equalizer pointer is alive.
        unsafe {
            self.lib
                .libvlc_audio_equalizer_get_amp_at_index(self.ptr.as_ptr(), band)
        }
    }

    pub fn set_amp(&mut self, band: u32, decibels: f32) -> Result<()> {
        // SAFETY: the equalizer pointer is alive.
        match unsafe {
            self.lib
                .libvlc_audio_equalizer_set_amp_at_index(self.ptr.as_ptr(), decibels, band)
        } {
            0 => Ok(()),
            _ => Err(Error::Call("could not set the band")),
        }
    }
}

impl Drop for Equalizer {
    fn drop(&mut self) {
        // SAFETY: the pointer came from libvlc_audio_equalizer_new and is released once.
        unsafe { self.lib.libvlc_audio_equalizer_release(self.ptr.as_ptr()) };
    }
}

/// The centre frequency of each equalizer band, in Hz.
pub fn band_frequencies(lib: &Lib) -> Vec<f32> {
    // SAFETY: libVLC has no preconditions for these reads.
    let count = unsafe { lib.libvlc_audio_equalizer_get_band_count() };
    (0..count)
        .map(|index| unsafe { lib.libvlc_audio_equalizer_get_band_frequency(index) })
        .collect()
}

/// An audio or subtitle track: libVLC's id for it, and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub id: i32,
    pub name: String,
}

impl Player {
    /// Applies an equalizer to this player's audio.
    pub fn set_equalizer(&self, equalizer: &Equalizer) -> Result<()> {
        // SAFETY: both pointers are alive.
        match unsafe {
            self.lib()
                .libvlc_media_player_set_equalizer(self.ptr.as_ptr(), equalizer.ptr.as_ptr())
        } {
            0 => Ok(()),
            _ => Err(Error::Call("could not apply the equalizer")),
        }
    }

    /// The audio tracks of the current media. libVLC lists "Disable" as id -1.
    pub fn audio_tracks(&self) -> Vec<Track> {
        // SAFETY: the player pointer is alive; the list is freed in descriptions.
        let list = unsafe {
            self.lib()
                .libvlc_audio_get_track_description(self.ptr.as_ptr())
        };
        self.descriptions(list)
    }

    /// The subtitle tracks of the current media. libVLC lists "Disable" as id -1.
    pub fn subtitle_tracks(&self) -> Vec<Track> {
        // SAFETY: the player pointer is alive; the list is freed in descriptions.
        let list = unsafe {
            self.lib()
                .libvlc_video_get_spu_description(self.ptr.as_ptr())
        };
        self.descriptions(list)
    }

    /// The id of the audio track playing, or -1 for none.
    pub fn audio_track(&self) -> i32 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_audio_get_track(self.ptr.as_ptr()) }
    }

    /// The id of the subtitle track showing, or -1 for none.
    pub fn subtitle_track(&self) -> i32 {
        // SAFETY: the player pointer is alive.
        unsafe { self.lib().libvlc_video_get_spu(self.ptr.as_ptr()) }
    }

    pub fn set_audio_track(&self, id: i32) -> Result<()> {
        // SAFETY: the player pointer is alive.
        match unsafe { self.lib().libvlc_audio_set_track(self.ptr.as_ptr(), id) } {
            0 => Ok(()),
            _ => Err(Error::Call("could not switch the audio track")),
        }
    }

    pub fn set_subtitle_track(&self, id: i32) -> Result<()> {
        // SAFETY: the player pointer is alive.
        match unsafe { self.lib().libvlc_video_set_spu(self.ptr.as_ptr(), id) } {
            0 => Ok(()),
            _ => Err(Error::Call("could not switch the subtitle track")),
        }
    }

    /// Copies a libVLC track list into `Track`s, then frees the list.
    fn descriptions(&self, list: *mut sys::libvlc_track_description_t) -> Vec<Track> {
        let mut tracks = Vec::new();
        let mut node = list;
        while !node.is_null() {
            // SAFETY: the list is valid until it is released below.
            let description = unsafe { &*node };
            let name = if description.psz_name.is_null() {
                String::new()
            } else {
                // SAFETY: libVLC gives a valid C string for each track name.
                unsafe { CStr::from_ptr(description.psz_name) }
                    .to_string_lossy()
                    .into_owned()
            };
            tracks.push(Track {
                id: description.i_id,
                name,
            });
            node = description.p_next;
        }
        if !list.is_null() {
            // SAFETY: the list came from libVLC and is released once.
            unsafe { self.lib().libvlc_track_description_list_release(list) };
        }
        tracks
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let lib = self.lib();
        // SAFETY: the same callback and data that were attached are detached
        // before the player is released, so no callback can see a freed sender.
        unsafe {
            let manager = lib.libvlc_media_player_event_manager(self.ptr.as_ptr());
            for &kind in EVENT_TYPES {
                lib.libvlc_event_detach(manager, kind, Some(on_event), self.sender.cast());
            }
            // The video callbacks are cleared before their state is freed.
            lib.libvlc_video_set_callbacks(self.ptr.as_ptr(), None, None, None, ptr::null_mut());
            lib.libvlc_video_set_format_callbacks(self.ptr.as_ptr(), None, None);
            lib.libvlc_media_player_release(self.ptr.as_ptr());
            drop(Box::from_raw(self.sender));
            drop(Box::from_raw(self.video_state));
        }
    }
}

/// The libVLC callback. It runs on libVLC's threads, so it only translates the
/// event and sends it. A panic must not unwind into C, so it is caught here.
unsafe extern "C" fn on_event(event: *const sys::libvlc_event_t, data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: libVLC passes a valid event and the sender we attached.
        let (event, sender) = unsafe { (&*event, &*(data as *const mpsc::Sender<Event>)) };
        if let Some(event) = translate(event) {
            let _ = sender.send(event);
        }
    }));
}

fn translate(event: &sys::libvlc_event_t) -> Option<Event> {
    // SAFETY: each union field read below matches the event type libVLC sent.
    let data = &event.u;
    Some(match event.type_ {
        sys::libvlc_MediaPlayerOpening => Event::Opening,
        sys::libvlc_MediaPlayerBuffering => {
            Event::Buffering(unsafe { data.media_player_buffering.new_cache } / 100.0)
        }
        sys::libvlc_MediaPlayerPlaying => Event::Playing,
        sys::libvlc_MediaPlayerPaused => Event::Paused,
        sys::libvlc_MediaPlayerStopped => Event::Stopped,
        sys::libvlc_MediaPlayerEndReached => Event::EndReached,
        sys::libvlc_MediaPlayerEncounteredError => Event::EncounteredError,
        sys::libvlc_MediaPlayerTimeChanged => {
            Event::TimeChanged(unsafe { data.media_player_time_changed.new_time })
        }
        sys::libvlc_MediaPlayerPositionChanged => {
            Event::PositionChanged(unsafe { data.media_player_position_changed.new_position })
        }
        sys::libvlc_MediaPlayerLengthChanged => {
            Event::LengthChanged(unsafe { data.media_player_length_changed.new_length })
        }
        sys::libvlc_MediaPlayerMuted => Event::Muted(true),
        sys::libvlc_MediaPlayerUnmuted => Event::Muted(false),
        sys::libvlc_MediaPlayerAudioVolume => {
            Event::VolumeChanged(unsafe { data.media_player_audio_volume.volume })
        }
        _ => return None,
    })
}
