//! Luminifex platform: the Windows side. Capture, audio, the encoder, the GPU,
//! the recorder and what is saved to disk. It implements the ports defined in
//! `luminifex-domain`. See `ARCHITECTURE.md`.

#[cfg(windows)]
pub mod audio;
#[cfg(windows)]
pub mod capture;
#[cfg(windows)]
pub mod capture_hotkey;
#[cfg(windows)]
pub mod clipboard_text;
#[cfg(windows)]
pub mod clips;
#[cfg(windows)]
pub mod compose;
#[cfg(windows)]
pub mod console;
pub mod data_dir;
#[cfg(windows)]
pub mod device_watch;
#[cfg(windows)]
pub mod dictifex;
#[cfg(windows)]
pub mod encode;
#[cfg(windows)]
pub mod gpu;
#[cfg(windows)]
pub mod hotkey;
#[cfg(windows)]
pub mod imagefile;
#[cfg(windows)]
pub mod live_stream;
#[cfg(windows)]
pub mod log_file;
#[cfg(windows)]
pub mod mf;
#[cfg(windows)]
pub mod mmcss;
#[cfg(windows)]
pub mod overlay_gpu;
#[cfg(windows)]
pub mod overlay_window;
#[cfg(windows)]
pub mod perf;
#[cfg(windows)]
pub mod presenter;
#[cfg(windows)]
pub mod recorder;
#[cfg(windows)]
pub mod recording;
#[cfg(windows)]
pub mod render;
#[cfg(windows)]
pub mod replay_machine;
#[cfg(test)]
mod scratch;
#[cfg(windows)]
pub mod screen;
#[cfg(windows)]
pub mod screen_io;
#[cfg(windows)]
pub mod secrets;
pub mod settings_store;
#[cfg(windows)]
pub mod snapshot;
#[cfg(windows)]
pub mod source_machine;
pub mod stats_log;
#[cfg(windows)]
pub mod system_lang;
pub mod take_audio;
#[cfg(windows)]
pub mod tap_capture;
#[cfg(windows)]
pub mod targets;
#[cfg(all(test, windows))]
mod test_support;
pub mod testsrc;
#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod ui_gpu;
pub mod wav;
pub mod worker;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
