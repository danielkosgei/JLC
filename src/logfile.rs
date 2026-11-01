//! The app's messages. Each one is printed to stderr, and also written to the log
//! file in the app folder when Save log is on. With Log details set to Errors
//! only, the file keeps just the errors.

use std::{
    fmt::Display,
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};

/// Records a failure.
pub fn error(message: impl Display) {
    record(true, message);
}

/// Records something that worked, such as a snapshot being saved.
pub fn info(message: impl Display) {
    record(false, message);
}

/// Where the log file is kept.
pub fn path() -> Option<std::path::PathBuf> {
    Some(crate::prefs::app_dir()?.join("jlc.log"))
}

fn record(is_error: bool, message: impl Display) {
    eprintln!("{message}");
    if !crate::prefs::save_log() || (!is_error && crate::prefs::log_detail() == "Errors only") {
        return;
    }
    let Some(path) = path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    else {
        return;
    };
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let level = if is_error { "ERROR" } else { "INFO" };
    let _ = writeln!(file, "{seconds} {level} {message}");
}
