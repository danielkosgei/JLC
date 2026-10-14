//! Lists the audio and subtitle tracks of one file.
//!
//! Usage: `cargo run -p libvlc --example tracks -- <media file>`

use std::{path::Path, time::Duration};

use libvlc::{Event, Instance, Media, Player};

fn main() {
    let file = std::env::args().nth(1).expect("usage: tracks <media file>");
    let dll = std::env::var("LIBVLC_DLL")
        .unwrap_or_else(|_| r"C:\Program Files\VideoLAN\VLC\libvlc.dll".into());

    let lib = libvlc::load(Path::new(&dll)).expect("load libvlc");
    let instance = Instance::new(&lib, &["--no-video", "--avcodec-hw=none"]).expect("instance");
    let player = Player::new(&instance).expect("player");
    let media = Media::from_path(&instance, Path::new(&file)).expect("media");
    player.set_media(&media);
    player.play().expect("play");

    // Tracks are only known once the media has started.
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if let Ok(Event::Playing) = player.events().recv_timeout(Duration::from_millis(50)) {
            break;
        }
    }
    std::thread::sleep(Duration::from_millis(300));

    println!(
        "audio: {:?} current {}",
        player.audio_tracks(),
        player.audio_track()
    );
    println!(
        "subtitles: {:?} current {}",
        player.subtitle_tracks(),
        player.subtitle_track()
    );
    if let Some(srt) = std::env::args().nth(2) {
        player.add_subtitle(Path::new(&srt)).expect("add subtitle");
        std::thread::sleep(Duration::from_millis(500));
        println!(
            "after subtitle: {:?} current {}",
            player.subtitle_tracks(),
            player.subtitle_track()
        );
    }
    player.stop();
}
