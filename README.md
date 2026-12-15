<p align="center">
  <img src="assets/icons/app-icon.svg" alt="JLC" width="128" height="128">
</p>

<h1 align="center">JLC</h1>

<p align="center">
  A VLC-style media player, built on <a href="https://www.gpui.rs">GPUI</a> and playing everything through <a href="https://www.videolan.org/vlc/libvlc.html">libVLC</a>.
</p>

<p align="center">
  <a href="https://github.com/danielkosgei/JLC/releases/latest"><img src="https://img.shields.io/github/v/release/danielkosgei/JLC?color=fe8019&label=release" alt="Latest release"></a>
  <a href="https://github.com/danielkosgei/JLC/actions/workflows/ci.yml"><img src="https://github.com/danielkosgei/JLC/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
  <img src="https://img.shields.io/badge/platforms-Windows_%7C_Linux-b8bb26" alt="Platforms: Windows and Linux">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT_OR_Apache--2.0-d3869b" alt="License: MIT OR Apache-2.0"></a>
</p>

---

## Download

<table align="center">
  <tr>
    <th>Platform</th>
    <th>File</th>
    <th>Install</th>
  </tr>
  <tr>
    <td><b>Windows</b> 10 and 11, 64-bit</td>
    <td><a href="https://github.com/danielkosgei/JLC/releases/latest/download/jlc-setup.exe"><code>jlc-setup.exe</code></a></td>
    <td>Run the installer</td>
  </tr>
  <tr>
    <td><b>Debian</b> and <b>Ubuntu</b>, 64-bit</td>
    <td><a href="https://github.com/danielkosgei/JLC/releases/latest/download/jlc_amd64.deb"><code>jlc_amd64.deb</code></a></td>
    <td><code>sudo apt install ./jlc_amd64.deb</code></td>
  </tr>
  <tr>
    <td><b>openSUSE</b> and <b>Fedora</b>, 64-bit</td>
    <td><a href="https://github.com/danielkosgei/JLC/releases/latest/download/jlc-x86_64.rpm"><code>jlc-x86_64.rpm</code></a></td>
    <td><code>sudo zypper install ./jlc-x86_64.rpm</code></td>
  </tr>
</table>

All downloads are on the [releases page](https://github.com/danielkosgei/JLC/releases).

## Install

### Windows

1. Run `jlc-setup.exe`.
2. Choose where to install. The default is `Program Files\JLC`, which needs administrator rights.
   To install just for your user, without administrator rights, run the installer with `/CURRENTUSER`.
3. Start JLC from the Start menu, or the desktop shortcut if you chose one.

The installer is not code-signed yet, so Windows may show a warning. Choose **More info**, then **Run anyway**.

To uninstall, use **Apps** in Windows Settings and choose **JLC**.

### Debian and Ubuntu

```bash
sudo apt install ./jlc_amd64.deb
```

`apt` installs libVLC and its plugins with JLC. Start JLC from your application menu, or run `jlc`.

To uninstall:

```bash
sudo apt remove jlc
```

### openSUSE and Fedora

```bash
sudo zypper install ./jlc-x86_64.rpm   # openSUSE
sudo dnf install ./jlc-x86_64.rpm      # Fedora
```

The package installs libVLC and its plugins with JLC. Start JLC from your application menu, or run `jlc`.

To uninstall:

```bash
sudo zypper remove jlc   # openSUSE
sudo dnf remove jlc      # Fedora
```

### First run

The first time JLC starts, a short setup asks for a theme and an accent colour, and for the folder that holds your videos. You can change these later from the settings window.

Your settings and library data are kept in `%APPDATA%\jlc` on Windows, and in `~/.config/jlc` on Linux. Uninstalling JLC leaves that folder in place.

## Features

- **Playback through libVLC**, so the formats and codecs are the ones VLC plays.
- **Library**: a media folder for videos, a music folder for songs, saved network streams, and playlists.
- **Resume and Continue Watching**: videos pick up where you left them, and the Home screen lists what you have not finished.
- **Subtitles**: add subtitle files, switch tracks, and adjust audio and subtitle delay.
- **Picture and sound**: an equalizer, video adjustments (hue, brightness, contrast, saturation, gamma), and frame-by-frame stepping.
- **Queue**: add files to a queue that plays after the current one.
- **Snapshots**: save the current picture as a PNG.
- **Themes**: light, dark or system, with a choice of accent colour.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| <kbd>Space</kbd> | Play or pause |
| <kbd>F</kbd> | Full screen |
| <kbd>←</kbd> / <kbd>→</kbd> | Seek back or forward 10 seconds |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Volume up or down |
| <kbd>M</kbd> | Mute |
| <kbd>&lt;</kbd> / <kbd>&gt;</kbd> | Previous or next video |
| <kbd>,</kbd> / <kbd>.</kbd> | Step back or forward one frame |
| <kbd>Q</kbd> | Show or hide the queue |
| <kbd>L</kbd> | Show or hide the library browser |
| <kbd>V</kbd> / <kbd>B</kbd> | Next subtitle track / next audio track |
| <kbd>Shift</kbd> + <kbd>S</kbd> | Save a snapshot |

## Build from source

You need a recent stable [Rust](https://rustup.rs) toolchain (edition 2024), and libVLC 3.0 installed, so the app can find it when it runs.

```sh
cargo run
```

For an optimized build:

```sh
cargo build --release
```

Windows release builds run without a console window. Debug builds keep one for logs.

### Linux

GPUI needs a few system libraries to build. See the
[GPUI installation guide](https://gpui.rs/docs/installation/) for the system
dependencies on your distribution. The Wayland and X11 features of `gpui_platform`
are enabled for Linux builds. At runtime the app loads libVLC by its library name (`libvlc.so.5`).

To force client-side window decorations:

```sh
JLC_WINDOW_DECORATIONS=client cargo run
```

## Project layout

```
crates/
  libvlc-sys/            Raw libVLC 3.0 bindings, generated and loaded at runtime
  libvlc/                Safe wrapper: players, media, events, video, tracks, equalizer
installer/
  jlc.iss                Inno Setup script for the Windows installer
scripts/
  regen-vlc-bindings.ps1 Regenerates the libVLC bindings from the vendored headers
  generate_icons.py      Regenerates the PNGs and .ico from app-icon.svg
src/
  engine.rs              The one libVLC player: commands, events, playback state
  media.rs               Media folder and music library
  streams.rs             Saved network streams
  playlists.rs           Saved playlists
  progress.rs            Resume points and watched state
  prefs.rs               Settings, saved as TOML
  onboarding.rs          First-run setup
  dialog.rs              Dialog windows
  player/                The player window: controls, browser, sidebar, panels, menus
  settings/              The settings window
  theme/                 Theme colours and accents
  workspace/             The main window
docs/
  wiring-checklist.md    What is wired to behaviour, and what is still open
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

libVLC is licensed under the LGPL 2.1 or later. The Windows installer includes its licence text and the plugins
it uses. See `THIRD-PARTY.txt` in the installed folder.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by
you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or
conditions.
