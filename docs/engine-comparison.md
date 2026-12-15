# Media engine comparison: libVLC vs mpv vs GStreamer

Status: draft for decision. Nothing here is implemented yet.

## What JLC needs from the engine

Mapped from the current `crates/libvlc` wrapper and `src/engine.rs`:

| Need | Used today for |
| --- | --- |
| Open local files and network streams | file open, handoff, `streams.rs` |
| Play, pause, stop, seek, rate, volume, mute | transport controls |
| Audio and subtitle track lists and selection | track menus, `cycle_subtitles` |
| Audio and subtitle delay | delay sliders |
| 10-band equalizer and preamp | equalizer panel |
| Video adjustments (brightness, contrast, etc.) | adjust controls |
| Snapshot at a chosen size | `take_snapshot` |
| Load an external subtitle file | `add_subtitle` |
| Per-frame video output into gpui images | video area (about 60 frames/s) |
| Playback events to the UI | `start_pump` event loop |

The hard requirement is the frame path. Frames must reach a gpui image every
frame without the UI thread blocking on the decoder.

## Summary

| | libVLC 3.0 (today) | mpv (libmpv) | GStreamer |
| --- | --- | --- | --- |
| Project type | Application's engine, LGPL-2.1 core | Player core, GPL by default; LGPL build possible | Multimedia framework, LGPL-2.1 |
| Rust binding today | Our own `libvlc-sys` + `libvlc` crates | `libmpv2`, `libmpv-sirno`, `mpv-engine` (new, small) | `gstreamer` / `gstreamer-app` from the GStreamer project |
| Rust binding maturity | We maintain it | Community crates, varying | Official, actively maintained |
| Frame extraction | Video callbacks (we already have this) | Render API, software (`MPV_RENDER_API_TYPE_SW`) | `appsink` with RGBA caps |
| Windows packaging | Bundled `libvlc.dll` + `plugins/` (working) | No official Windows build; community builds only | Official MSVC installers (1.28.x) |
| Track, delay and equalizer control | Full, already wrapped | Full (properties and commands) | Pipeline elements; must be wired by hand |
| Subtitle rendering | Built in | Built in (libass), best quality | Via `subtitleoverlay`/`textoverlay`; weaker |
| Format coverage | VLC's (very broad) | ffmpeg's (very broad) | Depends on installed plugins |
| Migration effort | None | Medium: rewrite `libvlc` crate to libmpv, keep the `Player` boundary | High: pipeline design for every feature |

## libVLC 3.0 (current)

Strengths
- Already works in JLC, including frame output, equalizer, delays, snapshots,
  and streams. Its behavior is the reference the app was designed against.
- Bundling is solved: DLL and plugins are copied beside the exe.

Weaknesses
- libVLC 3.0 is old. The 4.0 line is the successor and has no stable Rust
  story; upgrading would mean reworking the same module anyway.
- The bindings are ours to maintain (`crates/libvlc-sys` is generated from
  VLC 3.0.24 headers).

## mpv (libmpv)

Strengths
- Excellent playback quality, subtitle rendering (libass), and OSD behavior.
- Its property and command model maps well to our controls: `pause`,
  `time-pos`, `volume`, `mute`, `speed`, `aid`, `sid`, `audio-delay`,
  `sub-delay`, `af` for the equalizer, and `screenshot-raw` for snapshots.
- The render API has a software mode (`MPV_RENDER_API_TYPE_SW`), so frames
  can be copied into a buffer without OpenGL. This is the path that feeds gpui.

Weaknesses
- No official Windows binaries. We would ship a community build of
  `libmpv-2.dll` and track its updates ourselves.
- The default build is GPL. An LGPL build is possible but disables some
  features, which must be checked before we rely on it.
- Rust bindings are community-maintained. `mpv-engine` is new and small; its
  software-render path is the one that matters here, and it needs a real
  test before we depend on it.
- Our `Player` boundary is built around VLC's event model. mpv uses an event
  queue and property observers, so `start_pump` would change.

## GStreamer

Strengths
- LGPL-2.1, so bundling it is simpler for a closed or commercial release.
- Official MSVC installers for Windows (1.28.x), plus the Rust bindings
  maintained by the same project.
- `appsink` delivers decoded frames as buffers with a chosen format
  (for example RGBA), which is a clean fit for gpui images.
- Pipelines are explicit, so behavior is predictable and testable.

Weaknesses
- We would design the player ourselves: `playbin` covers basic playback, but
  track selection, subtitle delay, equalizer, and snapshots need custom
  elements or pipeline changes.
- Plugin selection matters. The Windows installer is large, and missing
  plugins are a common source of "this file won't play" bugs.
- Subtitle rendering is less polished than libass.

## Recommendation

For the goals stated so far (everywhere, own the backend, bundle cleanly on
Windows), GStreamer is the safer target:
- It has official Windows builds and official Rust bindings.
- Its LGPL license fits bundling without the GPL questions that come with
  mpv's default build.
- `appsink` makes the frame path simple.

The cost is real: we would rebuild the features VLC gives us for free, so
expect the largest migration effort.

mpv is the better choice if playback quality and VLC-like behavior matter
most, and we accept shipping a community libmpv build. Its software render
path also works for frames.

Either way, the migration should start by replacing the `libvlc` crate behind
the `Player` boundary described in `docs/wiring-checklist.md`, so the UI does
not change.

## Open questions before deciding

1. Is GPL acceptable for the shipped app, or must it stay LGPL?
2. Do we need subtitle quality beyond the basics (styled ASS subtitles)?
3. How much of the migration effort is acceptable before the next release?
4. Should the Linux build keep distro packages (`libvlc5`) or switch to
   bundled engine libraries?

## Still to verify (not checked here)

- That `mpv-engine`'s software render path produces correct RGBA frames on Windows.
- The exact LGPL build options for libmpv on Windows.
- The current GStreamer Windows installer license terms (the download page
  did not state them).
- Performance of 60 fps frame copies through each path, measured in JLC.
