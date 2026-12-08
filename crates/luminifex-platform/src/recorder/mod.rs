//! Live replay recording.
//!
//! A background thread taps every video frame, compresses it with the GPU's
//! H.264 encoder and keeps the newest footage in a [`ReplayRing`]. Saving cuts
//! a window out of the ring and writes it to an MP4 *without re-encoding*, on
//! its own short-lived thread so the live view is never held up.

mod camera_feed;
mod camera_video;
mod clip;
mod clip_take;
#[cfg(test)]
mod clip_take_tests;
mod closing;
mod ready_clip;
#[cfg(test)]
mod replay_tests;
mod runner;
mod session;
mod shared;
mod take;
mod take_camera;
#[cfg(test)]
mod take_camera_tests;
#[cfg(test)]
mod take_tests;
#[cfg(test)]
mod tests;

use camera_feed::CameraWorker;
use clip::{audio_tracks, in_background, write_clip};
use runner::run;
use shared::{RecCommand, Shared};

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::clips;
use crate::encode::{sequence_header, EncodeSettings, H264Encoder, Mp4Remuxer};
use crate::mf::MfSession;
use crate::recording::{disk_free_bytes, ActiveRecording};
use crate::worker::Worker;
use luminifex_domain::encoded::EncodedFrame;
use luminifex_domain::frame::{Frame, FrameSlot, FrameTap, PixelFormat};
use luminifex_domain::frame_feed::FrameFeed;
use luminifex_domain::pcm::{frames_to_ticks, AudioTap, PcmRing};
use luminifex_domain::recording::{
    audio_track_count, disk_level, part_path, DiskLevel, EndReason, RecordingInfo,
    RecordingOutcome, RecordingState, DISK_START_MIN_BYTES,
};
use luminifex_domain::recording::{RecorderStatus, ReplaySettings, SaveHandle, SavedClip};
use luminifex_domain::replay::ReplayRing;
use luminifex_domain::take::RecordTarget;

/// Frames the tap may hold before it starts dropping (about 130 ms at 60 fps).
const TAP_CAPACITY: usize = 8;
/// Audio blocks the tap may hold (about 640 ms of 10 ms blocks).
const AUDIO_TAP_CAPACITY: usize = 64;
/// How long the recorder waits for a frame before checking for a stop request.
const POLL: Duration = Duration::from_millis(100);
/// How long `Drop` waits for the recorder thread.
const STOP_TIMEOUT: Duration = Duration::from_secs(3);

/// Waiting for a save, which blocks the thread: for tests and tools, never for
/// the interface.
pub trait SaveHandleExt {
    /// Blocks until the save finishes, or `None` after `timeout`.
    fn wait(&self, timeout: Duration) -> Option<Result<SavedClip, String>>;
}

impl SaveHandleExt for SaveHandle {
    fn wait(&self, timeout: Duration) -> Option<Result<SavedClip, String>> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(result) = self.poll() {
                return Some(result);
            }
            if Instant::now() > deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Records the newest footage while it is alive. Dropping it stops recording;
/// the drop only waits if there is a file to finish.
pub struct ReplayRecorder {
    /// Where the pictures come from.
    feed: Mutex<FrameFeed>,
    tap: Arc<FrameTap>,
    audio_tap: Arc<AudioTap>,
    mic_tap: Arc<AudioTap>,
    shared: Arc<Shared>,
    /// Taken by `Drop`, which stops the thread (see [`closing`]).
    worker: Option<Worker>,
    /// The camera's thread, while there is a camera.
    camera: Mutex<Option<CameraWorker>>,
}

impl ReplayRecorder {
    /// Starts recording every frame published to `slot`.
    pub fn start(slot: Arc<FrameSlot>, settings: ReplaySettings) -> Self {
        Self::start_on(FrameFeed::Output(slot), settings)
    }

    /// Starts recording every frame of `feed`.
    pub fn start_on(feed: FrameFeed, settings: ReplaySettings) -> Self {
        let tap = Arc::new(FrameTap::new(TAP_CAPACITY));
        let audio_tap = Arc::new(AudioTap::new(AUDIO_TAP_CAPACITY));
        let mic_tap = Arc::new(AudioTap::new(AUDIO_TAP_CAPACITY));
        let shared = Arc::new(Shared::default());
        *shared.pcm.lock().unwrap_or_else(|e| e.into_inner()) = PcmRing::new(settings.keep_seconds);
        *shared.mic_pcm.lock().unwrap_or_else(|e| e.into_inner()) =
            PcmRing::new(settings.keep_seconds);
        *shared.ring.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(ReplayRing::new(settings.keep_seconds));
        shared
            .camera
            .footage()
            .ring
            .set_keep_seconds(settings.keep_seconds);
        shared.set_status(RecorderStatus::Starting);
        shared.note_feed(None, &feed);

        let mut worker = Worker::new(STOP_TIMEOUT);
        let (thread_tap, thread_audio, thread_mic, thread_shared) = (
            Arc::clone(&tap),
            Arc::clone(&audio_tap),
            Arc::clone(&mic_tap),
            Arc::clone(&shared),
        );
        let started = worker.spawn("replay-recorder", move |stop| {
            run(
                &thread_tap,
                &thread_audio,
                &thread_mic,
                &thread_shared,
                stop,
                settings,
            );
        });
        if started {
            feed.attach(Arc::clone(&tap));
        } else {
            shared.set_status(RecorderStatus::Failed(
                "could not start the recorder".into(),
            ));
        }
        Self {
            feed: Mutex::new(feed),
            tap,
            audio_tap,
            mic_tap,
            shared,
            worker: Some(worker),
            camera: Mutex::new(None),
        }
    }

    /// Reads other pictures from now on; what is held and recorded goes on.
    pub fn set_feed(&self, feed: FrameFeed) {
        let mut current = self.feed.lock().unwrap_or_else(|e| e.into_inner());
        current.detach();
        self.shared.note_feed(Some(&current), &feed);
        feed.attach(Arc::clone(&self.tap));
        *current = feed;
    }

    pub fn status(&self) -> RecorderStatus {
        self.shared
            .status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .unwrap_or(RecorderStatus::Starting)
    }

    /// Seconds of footage held right now. From the clean source, only what a
    /// clip by parts would have (R14).
    pub fn buffered_seconds(&self) -> f64 {
        let from = match self.shared.clean_from.load(Ordering::Relaxed) {
            i64::MAX => 0,
            clean_from => clean_from,
        };
        self.with_ring(|r| r.seconds_since(from)).unwrap_or(0.0)
    }

    /// Whether the clips by parts saved from now on also get a movie ready to
    /// share.
    pub fn set_ready_clip(&self, on: bool) {
        self.shared.ready_clip.store(on, Ordering::Relaxed);
    }

    /// Whether footage was thrown away because the picture changed, once for
    /// each time.
    pub fn take_restarted(&self) -> bool {
        self.shared.restarted.swap(false, Ordering::Relaxed)
    }

    /// Compressed bytes held right now.
    pub fn buffered_bytes(&self) -> usize {
        self.with_ring(|r| r.bytes()).unwrap_or(0) + self.shared.camera.footage().ring.bytes()
    }

    /// Frames compressed since the start.
    pub fn encoded_frames(&self) -> u64 {
        self.shared.encoded_frames.load(Ordering::Relaxed)
    }

    /// Frames the recorder could not keep up with.
    pub fn dropped_frames(&self) -> u64 {
        self.tap.dropped()
    }

    /// The queue the audio engine should feed (see `AudioEngine::set_tap`).
    pub fn audio_tap(&self) -> Arc<AudioTap> {
        Arc::clone(&self.audio_tap)
    }

    /// Where the microphone sends its audio.
    pub fn mic_tap(&self) -> Arc<AudioTap> {
        Arc::clone(&self.mic_tap)
    }

    /// Forgets everything the microphone recorded so far. Called when the
    /// microphone is turned off, so nothing it heard stays in the buffer.
    pub fn clear_mic(&self) {
        while self.mic_tap.take(Duration::ZERO).is_some() {}
        self.shared
            .mic_pcm
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    /// Shifts the recorded audio relative to the video, like the live sync
    /// control (positive delays the audio).
    pub fn set_audio_offset_ms(&self, ms: i32) {
        self.shared.audio_offset_ms.store(ms, Ordering::Relaxed);
    }

    /// Seconds of audio held right now.
    pub fn buffered_audio_seconds(&self) -> f64 {
        self.shared
            .pcm
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .duration_seconds()
    }

    /// Changes how much footage is kept.
    pub fn set_keep_seconds(&self, seconds: f64) {
        self.shared.camera.footage().ring.set_keep_seconds(seconds);
        self.shared
            .mic_pcm
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_keep_seconds(seconds);
        self.shared
            .pcm
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_keep_seconds(seconds);
        if let Some(ring) = self
            .shared
            .ring
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
        {
            ring.set_keep_seconds(seconds);
        }
    }

    /// Starts recording the whole session to `path` (a fragmented MP4). The
    /// file begins at the next keyframe, within about a second.
    pub fn start_recording(&self, path: PathBuf) -> Result<(), String> {
        self.record(RecordTarget::Movie(path))
    }

    /// Starts a take in `folder`: the video without sound, each sound in a
    /// file of its own and the manifest. It begins like a recording.
    pub fn start_take(&self, folder: PathBuf) -> Result<(), String> {
        self.record(RecordTarget::Take(folder))
    }

    fn record(&self, target: RecordTarget) -> Result<(), String> {
        if self.status() != RecorderStatus::Recording {
            return Err("the recorder is not running yet".into());
        }
        if disk_free_bytes(&target.video_path()).is_some_and(|free| free < DISK_START_MIN_BYTES) {
            return Err("not enough free disk space to record".into());
        }
        let mut state = self
            .shared
            .rec_state
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if *state != RecordingState::Idle {
            return Err("already recording".into());
        }
        *state = RecordingState::Starting;
        self.shared
            .rec_result
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        self.shared.rec_low_disk.store(false, Ordering::Relaxed);
        self.shared
            .rec_commands
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push_back(RecCommand::Start(target));
        Ok(())
    }

    /// Ends the recording; the result arrives through
    /// [`ReplayRecorder::take_recording_result`].
    pub fn stop_recording(&self) {
        self.shared
            .rec_commands
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push_back(RecCommand::Stop);
    }

    pub fn recording(&self) -> RecordingInfo {
        let state = *self
            .shared
            .rec_state
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let bytes = self
            .shared
            .rec_path
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .filter(|_| state == RecordingState::Recording)
            .and_then(|p| std::fs::metadata(p).ok())
            .map_or(0, |m| m.len());
        RecordingInfo {
            state,
            seconds: f64::from_bits(self.shared.rec_seconds.load(Ordering::Relaxed)),
            bytes,
            low_disk: self.shared.rec_low_disk.load(Ordering::Relaxed),
        }
    }

    /// The next file of a recording that has ended, with why (whether you
    /// stopped it or it ended by itself). Call until `None`: a recording that
    /// changed resolution reports each of its files.
    pub fn take_recording_result(&self) -> Option<RecordingOutcome> {
        self.shared
            .rec_result
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop_front()
    }

    /// Changes the free space below which a recording stops (for tests).
    pub fn set_disk_stop_bytes(&self, bytes: u64) {
        self.shared.disk_stop_bytes.store(bytes, Ordering::Relaxed);
    }

    /// Changes how long a start request waits for video (for tests).
    pub fn set_no_signal_timeout(&self, timeout: Duration) {
        self.shared
            .no_signal_ms
            .store(timeout.as_millis() as u64, Ordering::Relaxed);
    }

    fn with_ring<T>(&self, f: impl FnOnce(&ReplayRing) -> T) -> Option<T> {
        self.shared
            .ring
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(f)
    }

    /// Saves (at least) the last `seconds` to `path` on a background thread.
    pub fn save(&self, seconds: f64, path: PathBuf) -> SaveHandle {
        let asked = Instant::now();
        // Only pointers are taken, so the recorder keeps running while the
        // file is written.
        let frames = self.with_ring(|r| r.clip(seconds)).unwrap_or_default();
        let (game, mic) = match (frames.first(), frames.last()) {
            (Some(first), Some(last)) => {
                let (from, to) = (first.timestamp, last.timestamp + last.duration);
                let game = {
                    let pcm = self.shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
                    (!pcm.is_empty()).then(|| pcm.extract(from, to))
                };
                // The microphone only counts if it was heard during this clip.
                let mic = {
                    let pcm = self
                        .shared
                        .mic_pcm
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    pcm.end_ts()
                        .is_some_and(|end| end > from)
                        .then(|| pcm.extract(from, to))
                };
                (game, mic)
            }
            _ => (None, None),
        };
        let with_mic = mic.is_some();
        let tracks = audio_tracks(game, mic);
        let header = self
            .shared
            .header
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let stream = *self.shared.stream.lock().unwrap_or_else(|e| e.into_inner());

        in_background(asked, move || {
            let saved = write_clip(&frames, &tracks, header.as_deref(), stream, &path)?;
            Ok(SavedClip {
                mic: with_mic,
                ..saved
            })
        })
    }
}
