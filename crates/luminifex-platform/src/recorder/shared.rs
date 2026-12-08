//! What the recorder thread and its handle share: the footage, the state of
//! the recording and the requests for it.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::camera_feed::CameraControls;
use crate::encode::EncodeSettings;
use luminifex_domain::encoded::EncodedFrame;
use luminifex_domain::frame_feed::FrameFeed;
use luminifex_domain::pcm::PcmRing;
use luminifex_domain::recording::{
    RecorderStatus, RecordingOutcome, RecordingState, DISK_STOP_BYTES,
};
use luminifex_domain::replay::ReplayRing;
use luminifex_domain::take::RecordTarget;

/// A request for the recording, picked up by the recorder thread.
pub(super) enum RecCommand {
    Start(RecordTarget),
    Stop,
}

pub(super) struct Shared {
    /// Requests in order, so a quick start-then-stop is not lost.
    pub(super) rec_commands: Mutex<VecDeque<RecCommand>>,
    pub(super) rec_state: Mutex<RecordingState>,
    /// Footage written to the recording, as `f64` bits.
    pub(super) rec_seconds: AtomicU64,
    pub(super) rec_path: Mutex<Option<PathBuf>>,
    /// Outcome of the last recording, until the interface collects it.
    pub(super) rec_result: Mutex<VecDeque<RecordingOutcome>>,
    /// The disk is running low (set by the recorder thread).
    pub(super) rec_low_disk: AtomicBool,
    /// Free space below which a recording stops.
    pub(super) disk_stop_bytes: AtomicU64,
    /// How long a start request waits for video, in milliseconds.
    pub(super) no_signal_ms: AtomicU64,
    /// The zero of the shared timeline: video and audio are both stamped
    /// relative to this instant.
    pub(super) epoch: Instant,
    pub(super) pcm: Mutex<PcmRing>,
    /// The microphone, on the same timeline; empty while it is off.
    pub(super) mic_pcm: Mutex<PcmRing>,
    pub(super) audio_offset_ms: AtomicI32,
    pub(super) ring: Mutex<Option<ReplayRing>>,
    /// Footage was thrown away because the picture changed, and the app has
    /// not been told yet.
    pub(super) restarted: AtomicBool,
    /// Clips by parts also get a movie ready to share.
    pub(super) ready_clip: AtomicBool,
    /// A take begins with what the buffer holds.
    pub(super) take_from_replay: AtomicBool,
    pub(super) status: Mutex<Option<RecorderStatus>>,
    /// SPS/PPS of the stream, needed to build the MP4.
    pub(super) header: Mutex<Option<Vec<u8>>>,
    /// Size and nominal settings of the stream being recorded.
    pub(super) stream: Mutex<Option<EncodeSettings>>,
    pub(super) encoded_frames: AtomicU64,
    /// Since when, on the shared timeline, the buffer reads the clean source;
    /// `i64::MAX` while it reads the output.
    pub(super) clean_from: AtomicI64,
    /// What is set and read about the camera, and its footage.
    pub(super) camera: Arc<CameraControls>,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            rec_commands: Mutex::new(VecDeque::new()),
            rec_state: Mutex::new(RecordingState::Idle),
            rec_seconds: AtomicU64::new(0),
            rec_path: Mutex::new(None),
            rec_result: Mutex::new(VecDeque::new()),
            rec_low_disk: AtomicBool::new(false),
            disk_stop_bytes: AtomicU64::new(DISK_STOP_BYTES),
            no_signal_ms: AtomicU64::new(10_000),
            epoch: Instant::now(),
            pcm: Mutex::new(PcmRing::new(0.0)),
            mic_pcm: Mutex::new(PcmRing::new(0.0)),
            audio_offset_ms: AtomicI32::new(0),
            ring: Mutex::new(None),
            restarted: AtomicBool::new(false),
            ready_clip: AtomicBool::new(false),
            take_from_replay: AtomicBool::new(false),
            status: Mutex::new(None),
            header: Mutex::new(None),
            stream: Mutex::new(None),
            encoded_frames: AtomicU64::new(0),
            clean_from: AtomicI64::new(i64::MAX),
            camera: Arc::default(),
        }
    }
}

impl Shared {
    /// This instant on the shared timeline, in 100 ns units.
    pub(super) fn now(&self) -> i64 {
        (self.epoch.elapsed().as_nanos() / 100) as i64
    }

    /// Notes since when the buffer reads the clean source, as it passes from
    /// `old` (none as it starts) to `new`.
    pub(super) fn note_feed(&self, old: Option<&FrameFeed>, new: &FrameFeed) {
        let from = match (old, new) {
            (_, FrameFeed::Output(_)) => i64::MAX,
            (None, FrameFeed::Clean(_)) => 0,
            (Some(FrameFeed::Output(_)), FrameFeed::Clean(_)) => self.now(),
            (Some(FrameFeed::Clean(_)), FrameFeed::Clean(_)) => return,
        };
        self.clean_from.store(from, Ordering::Relaxed);
    }

    /// A new encoder gives the stream of `wanted`: what was held cannot go in
    /// the same file as what comes, so it goes.
    pub(super) fn new_stream(&self, wanted: EncodeSettings) {
        *self.stream.lock().unwrap_or_else(|e| e.into_inner()) = Some(wanted);
        *self.header.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if let Some(ring) = self.ring.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if !ring.is_empty() {
                self.restarted.store(true, Ordering::Relaxed);
            }
            ring.clear();
        }
    }

    /// Everything the buffer holds of the clean source, as pointers.
    pub(super) fn clean_footage(&self) -> Vec<Arc<EncodedFrame>> {
        let from = self.clean_from.load(Ordering::Relaxed);
        self.ring
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|ring| ring.clip_since(f64::MAX, from))
            .unwrap_or_default()
    }

    pub(super) fn set_status(&self, status: RecorderStatus) {
        *self.status.lock().unwrap_or_else(|e| e.into_inner()) = Some(status);
    }
}
