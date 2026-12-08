//! Fakes of the replay ports: a buffer, a microphone and the hotkeys that need
//! no GPU, no sound card and no keyboard. The test sets up what they report in
//! [`World`] and reads back what the code under test asked of them.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use luminifex_domain::audio_status::AudioStatus;
use luminifex_domain::camera::CameraFeed;
use luminifex_domain::frame_feed::FrameFeed;
use luminifex_domain::pcm::AudioTap;
use luminifex_domain::ports::{MicInput, ReplayBuffer, ReplayHotkeys, ReplayMachine};
use luminifex_domain::recording::{
    RecorderStatus, RecordingInfo, RecordingOutcome, RecordingState, ReplaySettings, SaveHandle,
    SavedClip,
};
use luminifex_domain::take::RecordTarget;

/// What the fakes share with the test: the test sets it up and reads it back.
#[derive(Default)]
pub struct World {
    pub status: Option<RecorderStatus>,
    pub info: Option<RecordingInfo>,
    pub outcomes: VecDeque<RecordingOutcome>,
    /// The video file of each recording asked for.
    pub started: Vec<PathBuf>,
    /// Where each of them was asked to go.
    pub targets: Vec<RecordTarget>,
    pub start_error: Option<String>,
    pub stops: u32,
    /// The frames per second of each camera the buffer was told of, or none.
    pub cameras: Vec<Option<u32>>,
    /// The camera the buffer had as each recording was asked for.
    pub camera_at_start: Vec<Option<u32>>,
    pub camera_delay: i32,
    pub camera_failed: bool,
    pub saves: Vec<(f64, PathBuf)>,
    /// The clips asked for by parts: their seconds and folder.
    pub clip_folders: Vec<(f64, PathBuf)>,
    pub save_result: Arc<Mutex<Option<Result<SavedClip, String>>>>,
    pub keep: Vec<f64>,
    /// Whether takes were last asked to begin with the buffer.
    pub take_from_replay: bool,
    /// How long ago each take folder was named for.
    pub take_folders_ago: Vec<Duration>,
    /// Whether clips were last asked to also get a movie ready to share.
    pub ready_clip: Option<bool>,
    /// The buffer threw its footage away and has not said so yet.
    pub restarted: bool,
    pub mics_opened: Vec<Option<String>>,
    pub mic_cleared: u32,
    pub mic_level: f32,
    /// What the microphone reports (`None` is running).
    pub mic_status: Option<AudioStatus>,
    pub hotkeys: (bool, bool),
    /// The scene slot whose hotkey was pressed.
    pub scene_hotkey: Option<usize>,
    pub free_bytes: Option<u64>,
    pub folder_ok: bool,
    pub shown: Vec<(Option<PathBuf>, PathBuf)>,
    pub buffers_started: u32,
    /// The pictures the buffer was given, at start and at each change: `true`
    /// for the clean source.
    pub feeds: Vec<bool>,
    /// Run each time the buffer is given other pictures, so a test can note
    /// how things are at that moment.
    pub at_feed: Option<Box<dyn FnMut() + Send>>,
    /// The queues the buffer hands out (made on first use, then the same).
    pub game_tap: Option<Arc<AudioTap>>,
    /// What the machine says about its encoder.
    pub encoder: luminifex_domain::navigation::EncoderInfo,
    pub mic_tap: Option<Arc<AudioTap>>,
}

pub type Shared = Arc<Mutex<World>>;

/// A world where the buffer is recording, the folder can be made and the disk
/// has plenty of room.
pub fn world() -> Shared {
    Arc::new(Mutex::new(World {
        status: Some(RecorderStatus::Recording),
        info: Some(idle_info()),
        folder_ok: true,
        free_bytes: Some(100 << 30),
        ..World::default()
    }))
}

pub fn idle_info() -> RecordingInfo {
    RecordingInfo {
        state: RecordingState::Idle,
        seconds: 0.0,
        bytes: 0,
        low_disk: false,
    }
}

pub struct FakeMachine(pub Shared);
pub struct FakeBuffer(Shared);
pub struct FakeMic(Shared);
pub struct FakeHotkeys(Shared);

impl ReplayMachine for FakeMachine {
    fn start_buffer(&self, feed: FrameFeed, _: ReplaySettings) -> Box<dyn ReplayBuffer> {
        let mut world = self.0.lock().unwrap();
        world.buffers_started += 1;
        world.feeds.push(matches!(feed, FrameFeed::Clean(_)));
        drop(world);
        Box::new(FakeBuffer(Arc::clone(&self.0)))
    }
    fn open_mic(&self, device: Option<String>, _: Arc<AudioTap>) -> Box<dyn MicInput> {
        self.0.lock().unwrap().mics_opened.push(device);
        Box::new(FakeMic(Arc::clone(&self.0)))
    }
    fn register_hotkeys(&self) -> Box<dyn ReplayHotkeys> {
        Box::new(FakeHotkeys(Arc::clone(&self.0)))
    }
    fn disk_free_bytes(&self, _: &Path) -> Option<u64> {
        self.0.lock().unwrap().free_bytes
    }
    fn new_clip_path(&self, folder: &Path) -> PathBuf {
        folder.join("clip.mp4")
    }
    fn new_recording_path(&self, folder: &Path) -> PathBuf {
        folder.join("recording.mp4")
    }
    fn new_take_folder(&self, folder: &Path, ago: Duration) -> PathBuf {
        self.0.lock().unwrap().take_folders_ago.push(ago);
        folder.join("take")
    }
    fn new_clip_folder(&self, folder: &Path) -> PathBuf {
        folder.join("clip")
    }
    fn create_folder(&self, _: &Path) -> bool {
        self.0.lock().unwrap().folder_ok
    }
    fn default_folder(&self) -> PathBuf {
        PathBuf::from("default-clips")
    }
    fn is_writable_folder(&self, folder: &Path) -> bool {
        folder != Path::new("read-only")
    }
    fn hotkey_labels(&self) -> (String, String) {
        ("Ctrl+S".into(), "Ctrl+R".into())
    }
    fn encoder(&self) -> luminifex_domain::navigation::EncoderInfo {
        self.0.lock().unwrap().encoder.clone()
    }
    fn show_saved(&self, newest: Option<&Path>, folder: &Path) {
        self.0
            .lock()
            .unwrap()
            .shown
            .push((newest.map(Path::to_owned), folder.to_owned()));
    }
}

impl ReplayBuffer for FakeBuffer {
    fn status(&self) -> RecorderStatus {
        self.0.lock().unwrap().status.clone().unwrap()
    }
    fn buffered_seconds(&self) -> f64 {
        12.5
    }
    fn buffered_bytes(&self) -> usize {
        3_000_000
    }
    fn take_restarted(&self) -> bool {
        std::mem::take(&mut self.0.lock().unwrap().restarted)
    }
    fn set_keep_seconds(&self, seconds: f64) {
        self.0.lock().unwrap().keep.push(seconds);
    }
    fn save(&self, seconds: f64, path: PathBuf) -> SaveHandle {
        let mut w = self.0.lock().unwrap();
        w.saves.push((seconds, path));
        SaveHandle::new(Arc::clone(&w.save_result))
    }
    fn save_take(&self, seconds: f64, folder: PathBuf) -> SaveHandle {
        let mut w = self.0.lock().unwrap();
        w.clip_folders.push((seconds, folder));
        SaveHandle::new(Arc::clone(&w.save_result))
    }
    fn set_take_from_replay(&self, on: bool) {
        self.0.lock().unwrap().take_from_replay = on;
    }
    fn set_ready_clip(&self, on: bool) {
        self.0.lock().unwrap().ready_clip = Some(on);
    }
    fn recording(&self) -> RecordingInfo {
        self.0.lock().unwrap().info.unwrap()
    }
    fn start_recording(&self, target: RecordTarget) -> Result<(), String> {
        let mut w = self.0.lock().unwrap();
        if let Some(e) = w.start_error.clone() {
            return Err(e);
        }
        let camera = w.cameras.last().copied().flatten();
        w.camera_at_start.push(camera);
        w.started.push(target.video_path());
        w.targets.push(target);
        Ok(())
    }
    fn stop_recording(&self) {
        self.0.lock().unwrap().stops += 1;
    }
    fn set_camera(&self, camera: Option<CameraFeed>) {
        let mut w = self.0.lock().unwrap();
        w.cameras.push(camera.map(|c| c.fps));
        w.camera_failed = false;
    }
    fn set_camera_delay_ms(&self, ms: i32) {
        self.0.lock().unwrap().camera_delay = ms;
    }
    fn camera_failed(&self) -> bool {
        self.0.lock().unwrap().camera_failed
    }
    fn set_feed(&self, feed: FrameFeed) {
        let clean = matches!(feed, FrameFeed::Clean(_));
        let mut world = self.0.lock().unwrap();
        world.feeds.push(clean);
        if let Some(note) = &mut world.at_feed {
            note();
        }
    }
    fn take_recording_result(&self) -> Option<RecordingOutcome> {
        self.0.lock().unwrap().outcomes.pop_front()
    }
    fn audio_tap(&self) -> Arc<AudioTap> {
        let mut world = self.0.lock().unwrap();
        Arc::clone(
            world
                .game_tap
                .get_or_insert_with(|| Arc::new(AudioTap::new(4))),
        )
    }
    fn mic_tap(&self) -> Arc<AudioTap> {
        let mut world = self.0.lock().unwrap();
        Arc::clone(
            world
                .mic_tap
                .get_or_insert_with(|| Arc::new(AudioTap::new(4))),
        )
    }
    fn clear_mic(&self) {
        self.0.lock().unwrap().mic_cleared += 1;
    }
}

impl MicInput for FakeMic {
    fn status(&self) -> AudioStatus {
        self.0
            .lock()
            .unwrap()
            .mic_status
            .clone()
            .unwrap_or(AudioStatus::Running)
    }
    fn level(&self) -> f32 {
        self.0.lock().unwrap().mic_level
    }
}

impl ReplayHotkeys for FakeHotkeys {
    fn take_save_pressed(&self) -> bool {
        std::mem::take(&mut self.0.lock().unwrap().hotkeys.0)
    }
    fn take_record_pressed(&self) -> bool {
        std::mem::take(&mut self.0.lock().unwrap().hotkeys.1)
    }
    fn take_scene_pressed(&self) -> Option<usize> {
        self.0.lock().unwrap().scene_hotkey.take()
    }
}
