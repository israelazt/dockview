//! The real implementation of the replay ports: the GPU recorder, the
//! microphone, the global hotkeys, the disk and the shell. `luminifex-core` only
//! sees the traits in `luminifex_domain::ports`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use luminifex_domain::audio_status::AudioStatus;
use luminifex_domain::camera::CameraFeed;
use luminifex_domain::frame_feed::FrameFeed;
use luminifex_domain::pcm::AudioTap;
use luminifex_domain::ports::{MicInput, ReplayBuffer, ReplayHotkeys, ReplayMachine};
use luminifex_domain::recording::{
    RecorderStatus, RecordingInfo, RecordingOutcome, ReplaySettings, SaveHandle,
};
use luminifex_domain::take::RecordTarget;

use crate::clips;
use crate::hotkey::{self, Hotkey};
use crate::recorder::ReplayRecorder;
use crate::recording::disk_free_bytes;
use crate::tap_capture::{CaptureSource, TapCapture};

/// The hardware encoders Windows lists, found once on a thread of their own
/// (asking takes a moment and must not hold up the window).
fn encoder_lookup() -> &'static std::sync::Mutex<Option<Vec<String>>> {
    use std::sync::{Mutex, OnceLock};
    static FOUND: OnceLock<Mutex<Option<Vec<String>>>> = OnceLock::new();
    FOUND.get_or_init(|| {
        let found = Mutex::new(None);
        // The lookup needs Media Foundation on its own thread.
        let _ = std::thread::Builder::new()
            .name("encoder-lookup".into())
            .spawn(|| {
                let names = crate::mf::MfSession::start()
                    .and_then(|session| crate::encode::hardware_h264_encoders(&session))
                    .unwrap_or_default();
                *encoder_lookup().lock().unwrap_or_else(|e| e.into_inner()) = Some(names);
            });
        found
    })
}

/// The machine the app really runs on.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlatformReplay;

impl ReplayMachine for PlatformReplay {
    fn start_buffer(&self, feed: FrameFeed, settings: ReplaySettings) -> Box<dyn ReplayBuffer> {
        Box::new(ReplayRecorder::start_on(feed, settings))
    }

    fn open_mic(&self, device: Option<String>, tap: Arc<AudioTap>) -> Box<dyn MicInput> {
        Box::new(TapCapture::start(CaptureSource::Device(device), 1.0, tap))
    }

    fn register_hotkeys(&self) -> Box<dyn ReplayHotkeys> {
        let hotkey = Hotkey::register();
        if !hotkey.is_registered() {
            luminifex_domain::log_warn!(
                "replay hotkey {} is taken by another program",
                hotkey::LABEL
            );
        }
        if !hotkey.record_registered() {
            luminifex_domain::log_warn!(
                "record hotkey {} is taken by another program",
                hotkey::RECORD_LABEL
            );
        }
        Box::new(hotkey)
    }

    fn disk_free_bytes(&self, folder: &Path) -> Option<u64> {
        disk_free_bytes(folder)
    }

    fn new_clip_path(&self, folder: &Path) -> PathBuf {
        let name = clips::clip_file_name(clips::local_time_now());
        clips::unique_path(folder, &name)
    }

    fn new_recording_path(&self, folder: &Path) -> PathBuf {
        let name = clips::recording_file_name(clips::local_time_now());
        clips::unique_path(folder, &name)
    }

    fn new_take_folder(&self, folder: &Path, ago: Duration) -> PathBuf {
        let name = clips::take_folder_name(clips::local_time_ago(ago));
        clips::unique_path(folder, &name)
    }

    fn new_clip_folder(&self, folder: &Path) -> PathBuf {
        let name = clips::clip_folder_name(clips::local_time_now());
        clips::unique_path(folder, &name)
    }

    fn create_folder(&self, folder: &Path) -> bool {
        std::fs::create_dir_all(folder).is_ok()
    }

    fn default_folder(&self) -> PathBuf {
        clips::default_folder()
    }

    fn is_writable_folder(&self, folder: &Path) -> bool {
        clips::is_writable_folder(folder)
    }

    fn hotkey_labels(&self) -> (String, String) {
        (hotkey::LABEL.to_owned(), hotkey::RECORD_LABEL.to_owned())
    }

    fn encoder(&self) -> luminifex_domain::navigation::EncoderInfo {
        use luminifex_domain::navigation::EncoderInfo;
        let found = encoder_lookup().lock().unwrap_or_else(|e| e.into_inner());
        match found.as_ref() {
            None => EncoderInfo::Checking,
            Some(names) => names
                .first()
                .cloned()
                .map_or(EncoderInfo::Missing, EncoderInfo::Found),
        }
    }

    fn show_saved(&self, newest: Option<&Path>, folder: &Path) {
        match newest {
            Some(file) if file.exists() => clips::reveal_file(file),
            _ => clips::open_folder(folder),
        }
    }
}

impl ReplayBuffer for ReplayRecorder {
    fn status(&self) -> RecorderStatus {
        ReplayRecorder::status(self)
    }

    fn buffered_seconds(&self) -> f64 {
        ReplayRecorder::buffered_seconds(self)
    }

    fn buffered_bytes(&self) -> usize {
        ReplayRecorder::buffered_bytes(self)
    }

    fn set_keep_seconds(&self, seconds: f64) {
        ReplayRecorder::set_keep_seconds(self, seconds);
    }

    fn save(&self, seconds: f64, path: PathBuf) -> SaveHandle {
        ReplayRecorder::save(self, seconds, path)
    }

    fn set_take_from_replay(&self, on: bool) {
        ReplayRecorder::set_take_from_replay(self, on);
    }

    fn set_ready_clip(&self, on: bool) {
        ReplayRecorder::set_ready_clip(self, on);
    }

    fn take_restarted(&self) -> bool {
        ReplayRecorder::take_restarted(self)
    }

    fn save_take(&self, seconds: f64, folder: PathBuf) -> SaveHandle {
        ReplayRecorder::save_take(self, seconds, folder)
    }

    fn recording(&self) -> RecordingInfo {
        ReplayRecorder::recording(self)
    }

    fn start_recording(&self, target: RecordTarget) -> Result<(), String> {
        match target {
            RecordTarget::Movie(file) => ReplayRecorder::start_recording(self, file),
            RecordTarget::Take(folder) => ReplayRecorder::start_take(self, folder),
        }
    }

    fn stop_recording(&self) {
        ReplayRecorder::stop_recording(self);
    }

    fn set_camera(&self, camera: Option<CameraFeed>) {
        ReplayRecorder::set_camera(self, camera);
    }

    fn set_camera_delay_ms(&self, ms: i32) {
        ReplayRecorder::set_camera_delay_ms(self, ms);
    }

    fn camera_failed(&self) -> bool {
        ReplayRecorder::camera_failed(self)
    }

    fn set_feed(&self, feed: FrameFeed) {
        ReplayRecorder::set_feed(self, feed);
    }

    fn take_recording_result(&self) -> Option<RecordingOutcome> {
        ReplayRecorder::take_recording_result(self)
    }

    fn audio_tap(&self) -> Arc<AudioTap> {
        ReplayRecorder::audio_tap(self)
    }

    fn mic_tap(&self) -> Arc<AudioTap> {
        ReplayRecorder::mic_tap(self)
    }

    fn clear_mic(&self) {
        ReplayRecorder::clear_mic(self);
    }
}

impl MicInput for TapCapture {
    fn status(&self) -> AudioStatus {
        TapCapture::status(self)
    }

    fn level(&self) -> f32 {
        TapCapture::level(self)
    }
}

impl ReplayHotkeys for Hotkey {
    fn take_save_pressed(&self) -> bool {
        self.take_pressed()
    }

    fn take_record_pressed(&self) -> bool {
        Hotkey::take_record_pressed(self)
    }

    fn take_scene_pressed(&self) -> Option<usize> {
        Hotkey::take_scene_pressed(self)
    }
}
