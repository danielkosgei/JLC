//! Opening a file from outside the app. Double-clicking a video starts a copy of
//! the app with the file's path. If a copy is already running, the path is sent
//! to it over a local socket, and the new copy exits, so there is one window.

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

/// Where the running copy listens. Only this machine can reach it.
const ADDRESS: &str = "127.0.0.1:47831";
const CONNECT_TIMEOUT: Duration = Duration::from_millis(300);

/// Sends `path` to the running copy. False if no copy is running.
pub fn send(path: &Path) -> bool {
    let Ok(address) = ADDRESS.parse() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) else {
        return false;
    };
    stream
        .write_all(format!("{}\n", path.display()).as_bytes())
        .is_ok()
}

/// Listens for paths sent by later copies. None if another copy is already listening.
pub fn listen() -> Option<Receiver<PathBuf>> {
    let listener = TcpListener::bind(ADDRESS).ok()?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                if sender.send(PathBuf::from(line)).is_err() {
                    return;
                }
            }
        }
    });
    Some(receiver)
}
