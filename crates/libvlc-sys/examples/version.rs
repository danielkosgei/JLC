//! Loads libVLC and prints its version. Pass the path to `libvlc.dll` as the
//! first argument; it defaults to the installed VLC.

use std::ffi::CStr;

use libvlc_sys::LibVlc;

fn main() {
    let dll = std::env::args()
        .nth(1)
        .unwrap_or_else(|| r"C:\Program Files\VideoLAN\VLC\libvlc.dll".into());

    // libvlc.dll loads libvlccore.dll from the search path, so its folder must
    // be on PATH before the load.
    if let Some(dir) = std::path::Path::new(&dll).parent() {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut joined = dir.as_os_str().to_owned();
        joined.push(";");
        joined.push(path);
        unsafe { std::env::set_var("PATH", joined) };
    }

    let vlc = unsafe { LibVlc::new(&dll) }.expect("failed to load libvlc");
    let version = unsafe { CStr::from_ptr(vlc.libvlc_get_version()) };
    println!("libVLC {}", version.to_string_lossy());

    let instance = unsafe { vlc.libvlc_new(0, std::ptr::null()) };
    println!("instance created: {}", !instance.is_null());
    unsafe { vlc.libvlc_release(instance) };
}
