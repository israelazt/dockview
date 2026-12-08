//! Instant replay, clips, recording and the microphone: the state and the
//! mechanics, without windows, settings or any real hardware.
//!
//! The service owns the replay buffer, the clip being saved, the global
//! hotkeys, the microphone and the "record as soon as the buffer is ready"
//! wait. It works only against the ports in `luminifex_domain::ports`, so it is
//! tested with fakes. It is given what it needs (a folder, a length, a device)
//! and reports back with [`AppEvent`]s instead of showing anything itself; the
//! app decides how an event is shown (today, a toast).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use luminifex_domain::events::AppEvent;
#[cfg(test)]
use luminifex_domain::frame::FrameSlot;
use luminifex_domain::frame_feed::FrameFeed;
use luminifex_domain::pcm::AudioTap;
use luminifex_domain::ports::{MicInput, ReplayBuffer, ReplayHotkeys, ReplayMachine};
use luminifex_domain::recording::{RecorderStatus, RecordingState, ReplaySettings, SaveHandle};
use luminifex_domain::take::RecordKind;

mod clips;
mod mic;
mod recording;
mod take;
mod take_camera;
#[cfg(test)]
mod tests;
mod voice;

#[cfg(test)]
use luminifex_domain::audio_status::AudioStatus;
#[cfg(test)]
use luminifex_domain::recording::RecordingInfo;
use mic::{smooth_level, MIC_RETRY_EVERY};
use take::TakeWatch;
use take_camera::CameraAsk;
use voice::VoiceAsk;

/// What pressing "record" means right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordToggle {
    /// A recording was running: it is being stopped.
    Stopped,
    /// It was waiting for the buffer to be ready: that wait is cancelled.
    WaitCancelled,
    /// The replay buffer is off and recording rides on its encoder: the app
    /// must switch the buffer on, then call [`ReplayService::wait_for_buffer`].
    NeedsBuffer,
    /// The buffer is on: recording starts as soon as it is running.
    Waiting,
}

/// Decides what a press of "record" does.
pub fn decide_toggle(recording: bool, waiting: bool, buffer_on: bool) -> RecordToggle {
    if recording {
        RecordToggle::Stopped
    } else if waiting {
        RecordToggle::WaitCancelled
    } else if !buffer_on {
        RecordToggle::NeedsBuffer
    } else {
        RecordToggle::Waiting
    }
}

/// What the buffer reports about itself.
#[derive(Debug, Clone, PartialEq)]
pub struct BufferInfo {
    pub status: RecorderStatus,
    pub buffered_seconds: f64,
    pub buffered_bytes: usize,
}

/// Warns once per recording when the disk runs low.
#[derive(Debug, Default)]
struct LowDiskWarning {
    warned: bool,
}

impl LowDiskWarning {
    /// Whether to warn now. The warning rearms when the recording is over.
    fn should_warn(&mut self, idle: bool, low_disk: bool) -> bool {
        if idle {
            self.warned = false;
            false
        } else if low_disk && !self.warned {
            self.warned = true;
            true
        } else {
            false
        }
    }
}

pub struct ReplayService {
    machine: Box<dyn ReplayMachine>,
    /// The instant-replay buffer; `Some` while it is on.
    recorder: Option<Box<dyn ReplayBuffer>>,
    /// A clip being written in the background.
    saving: Option<SaveHandle>,
    hotkeys: Option<Box<dyn ReplayHotkeys>>,
    /// The microphone; `Some` only while the user has it on.
    mic: Option<Box<dyn MicInput>>,
    /// Recording was asked for while the buffer was still starting.
    record_when_ready: bool,
    /// What the recording asked for last is: it is kept until the next one.
    record_kind: RecordKind,
    /// Takes begin with what the buffer holds.
    take_from_replay: bool,
    /// The newest clip or recording saved this session, to show in Explorer.
    last_saved: Option<PathBuf>,
    low_disk: LowDiskWarning,
    /// The camera of the buffer and of the next take (see `take_camera`).
    camera: CameraAsk,
    /// Which takes and clips have their voice cleaned (see `voice`).
    voice: VoiceAsk,
    /// The game's meter and the room left.
    watch: TakeWatch,
    /// Smoothed loudness for the meter.
    mic_level: f32,
    mic_level_at: Instant,
    /// The device the user asked the microphone for (`None` is the Windows
    /// default), kept to open it again if it goes away.
    mic_device: Option<String>,
    /// The microphone went away and has not been heard from since.
    mic_lost: bool,
    /// When to try to open a lost microphone again.
    mic_retry_at: Option<Instant>,
    mic_retry_every: Duration,
    events: Vec<AppEvent>,
}

impl ReplayService {
    pub fn new(machine: Box<dyn ReplayMachine>) -> Self {
        Self {
            machine,
            recorder: None,
            saving: None,
            hotkeys: None,
            mic: None,
            record_when_ready: false,
            record_kind: RecordKind::Movie,
            take_from_replay: false,
            last_saved: None,
            low_disk: LowDiskWarning::default(),
            camera: CameraAsk::default(),
            voice: VoiceAsk::default(),
            watch: TakeWatch::default(),
            mic_level: 0.0,
            mic_level_at: Instant::now(),
            mic_device: None,
            mic_lost: false,
            mic_retry_at: None,
            mic_retry_every: MIC_RETRY_EVERY,
            events: Vec::new(),
        }
    }

    /// What happened since the last call, for the app to show.
    pub fn take_events(&mut self) -> Vec<AppEvent> {
        std::mem::take(&mut self.events)
    }

    fn emit(&mut self, event: AppEvent) {
        self.events.push(event);
    }

    // -- folders and labels, which come from the machine ---------------------

    /// Where clips go unless the user chose another folder.
    pub fn default_folder(&self) -> PathBuf {
        self.machine.default_folder()
    }

    /// Whether files can be written to `folder`.
    pub fn is_writable_folder(&self, folder: &Path) -> bool {
        self.machine.is_writable_folder(folder)
    }

    /// How the hotkeys are written for the user: (save a clip, record).
    pub fn hotkey_labels(&self) -> (String, String) {
        self.machine.hotkey_labels()
    }

    /// The hardware video encoder of this PC, if it is known yet.
    pub fn encoder(&self) -> luminifex_domain::navigation::EncoderInfo {
        self.machine.encoder()
    }

    // -- hotkeys --------------------------------------------------------

    /// Registers the global hotkeys.
    pub fn register_hotkeys(&mut self) {
        self.hotkeys = Some(self.machine.register_hotkeys());
    }

    /// Which hotkeys were pressed since the last call: (save clip, record).
    pub fn take_hotkeys(&self) -> (bool, bool) {
        self.hotkeys.as_ref().map_or((false, false), |h| {
            (h.take_save_pressed(), h.take_record_pressed())
        })
    }

    /// The scene slot whose hotkey was pressed since the last call.
    pub fn take_scene_hotkey(&self) -> Option<usize> {
        self.hotkeys.as_ref().and_then(|h| h.take_scene_pressed())
    }

    // -- the buffer -----------------------------------------------------

    pub fn is_on(&self) -> bool {
        self.recorder.is_some()
    }

    /// Starts the buffer over the pictures of `feed`. The microphone rides on the recorder, so
    /// it closes first and the app reopens it if it wants it.
    pub fn start_buffer(&mut self, feed: FrameFeed, settings: ReplaySettings) {
        self.forget_mic();
        self.camera.forget_given();
        self.recorder = Some(self.machine.start_buffer(feed, settings));
    }

    /// Stops the buffer (and the microphone that rides on it). What a
    /// recording left to say is collected first: it would go with the buffer.
    pub fn stop_buffer(&mut self) {
        self.forget_mic();
        self.collect_outcomes();
        self.recorder = None;
    }

    /// Gives the buffer other pictures, if it is on.
    pub fn set_feed(&self, feed: FrameFeed) {
        if let Some(recorder) = &self.recorder {
            recorder.set_feed(feed);
        }
    }

    /// Where the game's sound goes to be recorded.
    pub fn audio_tap(&self) -> Option<Arc<AudioTap>> {
        self.recorder.as_ref().map(|r| r.audio_tap())
    }

    /// Where the microphone's sound goes to be recorded.
    pub fn mic_tap(&self) -> Option<Arc<AudioTap>> {
        self.recorder.as_ref().map(|r| r.mic_tap())
    }

    pub fn set_keep_seconds(&self, seconds: f64) {
        if let Some(recorder) = &self.recorder {
            recorder.set_keep_seconds(seconds);
        }
    }

    /// What the buffer reports, or `None` while it is off.
    pub fn buffer_info(&self) -> Option<BufferInfo> {
        self.recorder.as_ref().map(|r| BufferInfo {
            status: r.status(),
            buffered_seconds: r.buffered_seconds(),
            buffered_bytes: r.buffered_bytes(),
        })
    }

    // -- every tick -----------------------------------------------------

    /// Per-tick work: the meter, a recording waiting to start, finished
    /// recordings and clips, and the low-disk warning.
    pub fn poll(&mut self, folder: &Path) {
        let now = Instant::now();
        let dt = now.duration_since(self.mic_level_at).as_secs_f32();
        self.mic_level_at = now;
        let raw = self.mic.as_ref().map_or(0.0, |m| m.level());
        self.mic_level = smooth_level(self.mic_level, raw, dt);
        self.watch_mic(now);
        self.watch_take(folder, now, dt);
        self.watch_camera();

        if self.record_when_ready {
            self.begin_recording(folder);
        }

        self.collect_outcomes();

        if self.recorder.as_ref().is_some_and(|r| r.take_restarted()) {
            self.emit(AppEvent::ReplayRestarted);
        }

        if let Some(info) = self.recording_info() {
            let idle = info.state == RecordingState::Idle;
            if self.low_disk.should_warn(idle, info.low_disk) {
                self.emit(AppEvent::LowDisk);
            }
        }

        self.collect_clip();
    }
}
