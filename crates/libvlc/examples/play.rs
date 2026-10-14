//! Plays one file through the wrapper and prints the events it receives.
//!
//! Usage: `cargo run -p libvlc --example play -- <media file>`

use std::{path::Path, time::Duration};

use libvlc::{Event, Instance, Media, Player};

fn main() {
    let file = std::env::args().nth(1).expect("usage: play <media file>");
    let dll = std::env::var("LIBVLC_DLL")
        .unwrap_or_else(|_| r"C:\Program Files\VideoLAN\VLC\libvlc.dll".into());

    let lib = libvlc::load(Path::new(&dll)).expect("load libvlc");
    let instance = Instance::new(&lib, &["--no-video"]).expect("create instance");
    let player = Player::new(&instance).expect("create player");
    let media = Media::from_path(&instance, Path::new(&file)).expect("open media");

    player.set_media(&media);
    player.play().expect("play");

    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        match player.events().recv_timeout(Duration::from_millis(100)) {
            Ok(Event::TimeChanged(ms)) if ms % 500 < 120 => println!("time {ms} ms"),
            Ok(event) if !matches!(event, Event::TimeChanged(_) | Event::PositionChanged(_)) => {
                println!("{event:?}")
            }
            _ => {}
        }
        if player.state() == libvlc::State::Ended {
            break;
        }
    }

    println!("length {} ms, state {:?}", player.length(), player.state());
    player.stop();
}
