//! The ports: what the application needs from the machine, said as traits.
//!
//! The services in `luminifex-core` work only against these. The real
//! implementations (the GPU encoder, the microphone, the global hotkeys, the
//! shell) live in `luminifex-platform`; tests plug in fakes, so a service can be
//! tested without a capture card, a GPU or a window.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::audio_status::AudioStatus;
use crate::camera::CameraFeed;
use crate::device::{AudioDevice, DeviceLists};
use crate::frame::FrameSlot;
use crate::frame_feed::FrameFeed;
use crate::pcm::AudioTap;
pub use crate::ports_voice::{CleanJob, ReadinessCheck, VoiceCleaner};
use crate::recording::{
    RecorderStatus, RecordingInfo, RecordingOutcome, ReplaySettings, SaveHandle,
};
use crate::settings::RenderPreset;
use crate::sources::{
    CaptureOptions, CaptureStatus, CaptureTarget, Layer, MonitorInfo, ScreenOptions, ScreenStatus,
    WindowInfo,
};
use crate::stats::{ProcessUsage, Stats};
use crate::take::RecordTarget;

/// The replay buffer while it runs, and the recording that rides on it.
pub trait ReplayBuffer {
    fn status(&self) -> RecorderStatus;
    /// Footage held now, in seconds and in bytes.
    fn buffered_seconds(&self) -> f64;
    fn buffered_bytes(&self) -> usize;
    /// Whether footage was thrown away because the picture changed, once for
    /// each time.
    fn take_restarted(&self) -> bool;
    /// How much footage to keep, in seconds.
    fn set_keep_seconds(&self, seconds: f64);
    /// Saves (at least) the last `seconds` to `path` in the background.
    fn save(&self, seconds: f64, path: PathBuf) -> SaveHandle;
    /// The same by parts into `folder`: the video, each sound and the manifest,
    /// with nothing from before the buffer began to read the clean source.
    fn save_take(&self, seconds: f64, folder: PathBuf) -> SaveHandle;
    /// Whether the clips by parts saved from now on also get a movie ready to
    /// share.
    fn set_ready_clip(&self, on: bool);
    /// Whether the takes started from now on begin with what the buffer holds,
    /// instead of with the next picture.
    fn set_take_from_replay(&self, on: bool);

    fn recording(&self) -> RecordingInfo;
    fn start_recording(&self, target: RecordTarget) -> Result<(), String>;
    fn stop_recording(&self);
    /// The camera the buffer keeps and takes record, or none. While a
    /// recording is asked for or running, nothing changes.
    fn set_camera(&self, camera: Option<CameraFeed>);
    /// How late the camera arrives compared to the game; it also counts for a
    /// take already running.
    fn set_camera_delay_ms(&self, ms: i32);
    /// Whether the camera could not be recorded.
    fn camera_failed(&self) -> bool;
    /// Reads other pictures from now on, without starting over.
    fn set_feed(&self, feed: FrameFeed);
    /// How a recording (or one of its files) ended, once, in order.
    fn take_recording_result(&self) -> Option<RecordingOutcome>;

    /// Where the game's sound is delivered to be recorded.
    fn audio_tap(&self) -> Arc<AudioTap>;
    /// Where the microphone's sound is delivered to be recorded.
    fn mic_tap(&self) -> Arc<AudioTap>;
    /// Forgets the microphone's audio (it was turned off).
    fn clear_mic(&self);
}

/// An open microphone.
pub trait MicInput {
    fn status(&self) -> AudioStatus;
    /// Loudness of the last block, 0.0 to 1.0.
    fn level(&self) -> f32;
}

/// The global hotkeys of the replay: they work whatever window has the focus.
pub trait ReplayHotkeys {
    /// Whether "save a clip" was pressed since the last call.
    fn take_save_pressed(&self) -> bool;
    /// Whether "record" was pressed since the last call.
    fn take_record_pressed(&self) -> bool;
    /// The slot of the scene hotkey pressed since the last call: 0 is the plain
    /// source, 1 to 9 the scenes (`scene::scene_for_slot` says which).
    fn take_scene_pressed(&self) -> Option<usize>;
}

/// Everything the replay needs from the machine.
pub trait ReplayMachine {
    /// Starts the buffer over the pictures of `feed`.
    fn start_buffer(&self, feed: FrameFeed, settings: ReplaySettings) -> Box<dyn ReplayBuffer>;
    /// Opens a microphone (`None` is the Windows default input) feeding `tap`.
    fn open_mic(&self, device: Option<String>, tap: Arc<AudioTap>) -> Box<dyn MicInput>;
    /// Registers the global hotkeys. One that another program has is only
    /// reported (by the implementation); the rest keep working.
    fn register_hotkeys(&self) -> Box<dyn ReplayHotkeys>;

    /// Free bytes on the disk that holds `folder`, when it can be told.
    fn disk_free_bytes(&self, folder: &Path) -> Option<u64>;
    /// A name for a new clip in `folder` that no existing file has.
    fn new_clip_path(&self, folder: &Path) -> PathBuf;
    /// A name for a new recording in `folder` that no existing file has.
    fn new_recording_path(&self, folder: &Path) -> PathBuf;
    /// A name for the folder of a new take in `folder` that nothing has, of a
    /// take whose footage began `ago`.
    fn new_take_folder(&self, folder: &Path, ago: Duration) -> PathBuf;
    /// A name for the folder of a clip by parts in `folder` that nothing has.
    fn new_clip_folder(&self, folder: &Path) -> PathBuf;
    /// Makes sure `folder` exists; whether it does.
    fn create_folder(&self, folder: &Path) -> bool;
    /// Shows the newest saved file (if it still exists), else opens `folder`.
    fn show_saved(&self, newest: Option<&Path>, folder: &Path);
    /// Where clips go unless the user chose another folder.
    fn default_folder(&self) -> PathBuf;
    /// Whether files can be written to `folder`.
    fn is_writable_folder(&self, folder: &Path) -> bool;
    /// The hardware video encoder of this PC. Asking never waits: it says
    /// `Checking` until the machine knows.
    fn encoder(&self) -> crate::navigation::EncoderInfo {
        crate::navigation::EncoderInfo::Checking
    }
    /// How the hotkeys are written for the user: (save a clip, record).
    fn hotkey_labels(&self) -> (String, String);
}

/// What the PC says about itself.
pub trait SystemProbe {
    /// CPU and memory this process used since the last call.
    fn sample_usage(&self) -> ProcessUsage;
    /// Installed RAM, in bytes.
    fn total_ram_bytes(&self) -> u64;
}

/// Where the once-a-second measurements are written to (a diagnostics log).
pub trait StatsSink {
    fn record(&mut self, stats: &Stats);
}

// ---------------------------------------------------------------------------
// The video and audio sources
// ---------------------------------------------------------------------------

/// A capture card (or camera) that is open. Dropping it closes the device.
pub trait CaptureHandle {
    fn status(&self) -> CaptureStatus;
}

/// A monitor or window being captured. Dropping it stops the capture.
pub trait ScreenHandle {
    fn status(&self) -> ScreenStatus;
}

/// The capture card's sound being played to the speakers. Dropping it stops it.
pub trait AudioPlayback {
    fn status(&self) -> AudioStatus;
    fn set_volume(&self, volume: f32);
    fn set_offset_ms(&self, offset_ms: i32);
    /// Starts (or with `None`, stops) feeding every block to the recorder.
    fn set_tap(&self, tap: Option<Arc<AudioTap>>);
    /// Audio buffered for the sync offset, in milliseconds.
    fn buffered_ms(&self) -> u32;
}

/// The drawing of several sources into one picture. Dropping it stops it.
pub trait SceneCompositor {
    /// Replaces the layers (a scene change or an edit).
    fn set_layers(&self, layers: Vec<Layer>);
}

/// Which sound to listen to when a screen is captured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loopback {
    /// Everything the PC plays.
    System,
    /// What one program (and the programs it started) plays.
    Process(u32),
}

/// Everything the application needs to get pictures and sound from the machine.
pub trait SourceMachine {
    /// Opens the capture card with this device link, publishing to `slot`.
    fn start_capture(
        &self,
        symbolic_link: String,
        options: CaptureOptions,
        slot: Arc<FrameSlot>,
    ) -> Box<dyn CaptureHandle>;
    /// Captures a monitor or a window, publishing to `slot`.
    fn start_screen(
        &self,
        target: CaptureTarget,
        options: ScreenOptions,
        slot: Arc<FrameSlot>,
    ) -> Box<dyn ScreenHandle>;
    /// A synthetic picture (colour bars), for tests and previews. The handle
    /// only keeps it alive.
    fn start_test_pattern(&self, slot: Arc<FrameSlot>, fps: u32) -> Box<dyn std::any::Any>;

    fn list_monitors(&self) -> Vec<MonitorInfo>;
    fn list_windows(&self) -> Vec<WindowInfo>;
    /// The capture cards and audio inputs that exist now, as of the last scan.
    /// It never waits: the machine keeps the lists up to date on its own.
    fn devices(&self) -> DeviceLists;

    /// Plays the sound of the audio device `device_id` to the speakers.
    fn start_playback(
        &self,
        device_id: String,
        volume: f32,
        offset_ms: i32,
    ) -> Box<dyn AudioPlayback>;
    /// Listens to what the PC (or one program) plays, feeding `tap`; it is not
    /// played back.
    fn start_loopback(&self, source: Loopback, tap: Arc<AudioTap>) -> Box<dyn MicInput>;
    /// The audio input Windows treats as the default, if there is one.
    fn default_capture_device(&self) -> Option<AudioDevice>;

    /// Draws `layers` into one picture of `width` x `height`, published to `out`.
    fn start_compositor(
        &self,
        layers: Vec<Layer>,
        out: Arc<FrameSlot>,
        width: u32,
        height: u32,
    ) -> Box<dyn SceneCompositor>;
}

// ---------------------------------------------------------------------------
// The window
// ---------------------------------------------------------------------------

/// What the application asks of the window it is shown in. The binary
/// implements it with the real window; [`NullHost`] does nothing, for tests.
pub trait Host {
    /// Enters or leaves full screen.
    fn set_fullscreen(&self, on: bool);
    /// Switches how the video is scaled to the window.
    fn set_render_preset(&self, preset: RenderPreset);
    /// Hides (or shows again) the window from screen captures, so a captured
    /// screen does not show the viewer inside itself.
    fn exclude_from_capture(&self, on: bool);
    /// Lets the user pick a folder, starting at `start`; `None` if cancelled.
    fn pick_folder(&self, start: &Path) -> Option<PathBuf>;
    /// Size of the window's drawing area, in physical pixels.
    fn window_size(&self) -> (u32, u32);
    /// The system's name for the monitor the window is on (for example
    /// `\\.\DISPLAY1`), when it is known.
    fn window_monitor(&self) -> Option<String>;
    /// Refresh rate of the monitor the window is on, in Hz.
    fn monitor_hz(&self) -> Option<f32>;
    /// Time the GPU takes to draw a frame, in milliseconds.
    fn gpu_ms(&self) -> Option<f32>;
    /// Asks for the next frame to be drawn.
    fn request_redraw(&self);
    /// Starts a screenshot in `mode` (the window takes it from here: it needs
    /// the screen, the overlay and the clipboard).
    fn start_capture(&self, mode: crate::select::Mode);
    /// Shows the window and brings it forward (it may be hidden in the tray).
    fn show_window(&self);
    /// Shows `path` in the file manager, selected.
    fn reveal_file(&self, path: &Path);
    /// Ends the program.
    fn quit(&self);
}

/// A window that is not there: every request is ignored.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullHost;

impl Host for NullHost {
    fn set_fullscreen(&self, _: bool) {}
    fn set_render_preset(&self, _: RenderPreset) {}
    fn exclude_from_capture(&self, _: bool) {}
    fn pick_folder(&self, _: &Path) -> Option<PathBuf> {
        None
    }
    fn window_size(&self) -> (u32, u32) {
        (0, 0)
    }
    fn window_monitor(&self) -> Option<String> {
        None
    }
    fn monitor_hz(&self) -> Option<f32> {
        None
    }
    fn gpu_ms(&self) -> Option<f32> {
        None
    }
    fn request_redraw(&self) {}
    fn start_capture(&self, _: crate::select::Mode) {}
    fn show_window(&self) {}
    fn reveal_file(&self, _: &Path) {}
    fn quit(&self) {}
}

// ---------------------------------------------------------------------------
// Screenshots
// ---------------------------------------------------------------------------
//
// Luminifex is meant to run on Windows, Linux and iOS, so what a screenshot
// needs from the system is described here and each platform implements it:
// grabbing the screen, writing the picture out, and showing the selection
// overlay. Everything else (the target, the selector, cutting a shape) is in
// the domain and the same everywhere.

/// Grabs stills of the screen. Rectangles are in virtual-screen pixels.
pub trait ScreenGrabber {
    /// The monitors and where they sit.
    fn desktop(&self) -> crate::desktop::Desktop;
    /// What is on `rect` now.
    fn grab_rect(
        &self,
        rect: crate::desktop::PxRect,
        cursor: bool,
    ) -> Result<crate::image::Image, String>;
    /// A window, whole even if other windows cover it, by its handle.
    fn grab_window(&self, handle: isize, cursor: bool) -> Result<crate::image::Image, String>;
    /// The windows that can be captured, the one on top first.
    fn windows(&self) -> Vec<WindowInfo>;
    /// Where a window is on the virtual screen, for the window mode of the
    /// selection (`None` when it is gone).
    fn window_rect(&self, handle: isize) -> Option<crate::desktop::PxRect>;
}

/// Where a finished picture goes.
pub trait ImageOutput {
    /// Writes the picture to `path` in `format`.
    fn save(
        &self,
        image: &crate::image::Image,
        path: &std::path::Path,
        format: crate::image::ImageFormat,
    ) -> Result<(), String>;
    /// Puts the picture on the clipboard.
    fn copy(&self, image: &crate::image::Image) -> Result<(), String>;
}

/// What a picture of the game needs from the system, besides writing it out.
/// It is used from a worker thread.
pub trait StillOutput: ImageOutput + Send + Sync {
    /// The folder the pictures go to.
    fn folder(&self) -> PathBuf;
    /// The local date and time, `((year, month, day), (hour, minute, second))`.
    fn clock(&self) -> ((u16, u16, u16), (u16, u16, u16));
}

/// How the selection overlay starts.
#[derive(Debug, Clone, Copy)]
pub struct PickOptions {
    /// The mode it starts in (the buttons change it).
    pub mode: crate::select::Mode,
    /// The language of the buttons.
    pub lang: crate::i18n::Lang,
}

/// The overlay where the user picks what to capture: the frozen, dimmed
/// screen over every monitor.
pub trait SelectionOverlay {
    /// Shows `frozen` (the picture of the whole virtual screen, whose corner is
    /// the corner of `desktop`'s bounds) and lets the user choose with the
    /// selector (`windows` are the rectangles for the window mode, topmost
    /// first). Returns what was chosen, or `None` if it was cancelled.
    fn pick(
        &self,
        frozen: &crate::image::Image,
        desktop: &crate::desktop::Desktop,
        windows: Vec<crate::desktop::PxRect>,
        options: &PickOptions,
    ) -> Option<crate::select::Selection>;
}

// ---------------------------------------------------------------------------
// The capture hotkey
// ---------------------------------------------------------------------------

/// A registered global hotkey: it is pressed whatever window has the focus.
pub trait CaptureTrigger {
    /// Whether it was pressed since the last call.
    fn take_pressed(&self) -> bool;
}

/// Registers the global hotkey that starts a screenshot.
pub trait CaptureHotkeys {
    /// Registers `spec`. The trigger stops working (the hotkey is given back)
    /// when it is dropped. The error says why it could not be had, usually
    /// because another program already owns that combination.
    fn register(&self, spec: &crate::hotkey::HotkeySpec)
        -> Result<Box<dyn CaptureTrigger>, String>;
    /// Whether the system keeps this combination for itself even though it
    /// lets a program register it (Windows with Print Screen, while its
    /// Snipping Tool setting is on): the program then never gets the key.
    fn kept_by_system(&self, _spec: &crate::hotkey::HotkeySpec) -> bool {
        false
    }
}
