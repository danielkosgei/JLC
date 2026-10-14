//! Plays one video through the video callbacks and counts the frames it draws.
//!
//! Usage: `cargo run -p libvlc --example frames -- <video file>`

use std::{path::Path, time::Duration};

use libvlc::{Event, Instance, Media, Player};

fn main() {
    let file = std::env::args().nth(1).expect("usage: frames <video file>");
    let dll = std::env::var("LIBVLC_DLL")
        .unwrap_or_else(|_| r"C:\Program Files\VideoLAN\VLC\libvlc.dll".into());

    let lib = libvlc::load(Path::new(&dll)).expect("load libvlc");
    let instance = Instance::new(&lib, &["--avcodec-hw=none"]).expect("create instance");
    let player = Player::new(&instance).expect("create player");
    let media = Media::from_path(&instance, Path::new(&file)).expect("open media");

    player.set_media(&media);
    player.play().expect("play");

    let video = player.video();
    let mut frames = 0;
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        if let Some(frame) = video.take_latest() {
            frames += 1;
            if frames == 1 {
                println!(
                    "first frame {}x{}, {} bytes",
                    frame.width,
                    frame.height,
                    frame.pixels.len()
                );
            }
        }
        if let Ok(Event::EndReached) = player.events().recv_timeout(Duration::from_millis(5)) {
            break;
        }
    }
    println!("frames drawn: {frames}");
}
