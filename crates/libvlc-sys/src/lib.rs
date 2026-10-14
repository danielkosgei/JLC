//! Raw libVLC 3.0 bindings.
//!
//! `bindings.rs` is generated from the pinned SDK headers in `vendor/` by
//! `scripts/regen-vlc-bindings.ps1`, and committed so building does not need
//! libclang. The library is loaded at runtime, so the app can report a missing
//! `libvlc.dll` instead of failing to start. Use [`LibVlc::load`] to open it.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

// The bindings are generated: they carry no hand-written safety notes, and mirror
// libVLC's signatures, which some take many arguments.
#[allow(clippy::missing_safety_doc, clippy::too_many_arguments)]
mod bindings;

pub use bindings::*;
