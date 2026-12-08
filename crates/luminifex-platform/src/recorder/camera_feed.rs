//! The camera the buffer keeps: a thread of its own that compresses its
//! pictures for as long as the buffer is told of it (D17), with what the
//! recorder's handle and a take set and read about it.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use luminifex_domain::camera::CameraFeed;
use luminifex_domain::encoded::EncodedFrame;
use luminifex_domain::frame::FrameTap;
use luminifex_domain::recording::RecordingState;
use luminifex_domain::replay::ReplayRing;

use super::camera_video::CameraVideo;
use super::take_camera::CameraLink;
use super::{ReplayRecorder, POLL, TAP_CAPACITY};
use crate::encode::EncodeSettings;
use crate::worker::Worker;

/// How long stopping the camera's thread waits for it.
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

/// The newest footage of the camera, with what is needed to write it.
pub(super) struct Footage {
    pub(super) ring: ReplayRing,
    /// SPS/PPS of the stream, needed to build the MP4.
    pub(super) header: Option<Vec<u8>>,
    /// Size and nominal settings of what the ring holds.
    pub(super) settings: Option<EncodeSettings>,
}

/// The camera's part of a clip, shared with its footage.
pub(super) struct CameraParts {
    pub(super) frames: Vec<Arc<EncodedFrame>>,
    pub(super) header: Option<Vec<u8>>,
    pub(super) settings: EncodeSettings,
    /// How late the camera arrives compared to the game.
    pub(super) delay_ms: i32,
    /// To say so if its file cannot be written.
    pub(super) controls: Arc<CameraControls>,
}

/// What the camera's thread shares with the recorder's handle and the take.
pub(super) struct CameraControls {
    pub(super) delay_ms: AtomicI32,
    /// The camera could not be recorded.
    failed: AtomicBool,
    /// Whether there is a thread that can record a take.
    pub(super) running: AtomicBool,
    /// A take waiting for the thread to take it up.
    pub(super) take: Mutex<Option<Arc<CameraLink>>>,
    footage: Mutex<Footage>,
}

impl Default for CameraControls {
    fn default() -> Self {
        Self {
            delay_ms: AtomicI32::new(0),
            failed: AtomicBool::new(false),
            running: AtomicBool::new(false),
            take: Mutex::new(None),
            footage: Mutex::new(Footage {
                ring: ReplayRing::new(0.0),
                header: None,
                settings: None,
            }),
        }
    }
}

impl CameraControls {
    pub(super) fn fail(&self, why: &str) {
        luminifex_domain::log_warn!("the camera is not recorded: {why}");
        self.failed.store(true, Ordering::Relaxed);
    }

    pub(super) fn footage(&self) -> MutexGuard<'_, Footage> {
        self.footage.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The camera's footage between two instants of the shared timeline, if
    /// it has any there.
    pub(super) fn clip(self: &Arc<Self>, from: i64, to: i64) -> Option<CameraParts> {
        let footage = self.footage();
        let frames = footage.ring.window(from, to);
        let settings = footage.settings.filter(|_| !frames.is_empty())?;
        Some(CameraParts {
            frames,
            header: footage.header.clone(),
            settings,
            delay_ms: self.delay_ms.load(Ordering::Relaxed),
            controls: Arc::clone(self),
        })
    }

    /// Hands over the take that is waiting, if one is.
    pub(super) fn waiting_take(&self) -> Option<Arc<CameraLink>> {
        self.take.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Forgets the camera there was: its footage and whether it failed.
    fn forget(&self) {
        let mut footage = self.footage();
        footage.ring.clear();
        footage.header = None;
        footage.settings = None;
        self.failed.store(false, Ordering::Relaxed);
    }
}

/// The camera's thread, for as long as it is alive.
pub(super) struct CameraWorker {
    feed: CameraFeed,
    /// Dropped after `Drop::drop` has detached the tap: stops the thread.
    worker: Option<Worker>,
}

impl CameraWorker {
    /// Starts compressing the pictures of `feed`; `epoch` is the zero of the
    /// shared timeline.
    fn start(controls: &Arc<CameraControls>, epoch: Instant, feed: CameraFeed) -> Option<Self> {
        let tap = Arc::new(FrameTap::new(TAP_CAPACITY));
        feed.slot.set_tap(Some(Arc::clone(&tap)));
        controls.running.store(true, Ordering::SeqCst);
        let (shared, wanted) = (Arc::clone(controls), feed.clone());
        let mut worker = Worker::new(STOP_TIMEOUT);
        let started = worker.spawn("camera-recorder", move |stop| {
            if let Err(e) = run(&tap, &shared, epoch, wanted, stop) {
                shared.fail(&e);
            }
            shared.running.store(false, Ordering::SeqCst);
            // A take that arrived too late gets nothing, and is told so.
            if let Some(take) = shared.waiting_take() {
                take.close();
            }
        });
        if !started {
            feed.slot.set_tap(None);
            controls.running.store(false, Ordering::SeqCst);
            controls.fail("its thread could not be started");
            return None;
        }
        Some(Self {
            feed,
            worker: Some(worker),
        })
    }

    /// No more pictures for the thread.
    pub(super) fn detach(&self) {
        self.feed.slot.set_tap(None);
    }

    /// Detaches now and hands over the thread, to be waited for elsewhere. It
    /// never touches the camera again, which by then may feed another buffer.
    pub(super) fn retire(mut self) -> Option<Worker> {
        self.worker.take()
    }
}

impl Drop for CameraWorker {
    fn drop(&mut self) {
        self.detach();
    }
}

/// The thread: compresses every picture until told to stop.
fn run(
    tap: &FrameTap,
    controls: &Arc<CameraControls>,
    epoch: Instant,
    feed: CameraFeed,
    stop: &AtomicBool,
) -> Result<(), String> {
    let mut video = CameraVideo::new(controls, epoch, feed)?;
    let result = follow(tap, &mut video, stop);
    // What a take was given stays, whether this ended well or not.
    let closed = video.end_take(tap);
    result.and(closed)
}

fn follow(tap: &FrameTap, video: &mut CameraVideo, stop: &AtomicBool) -> Result<(), String> {
    while !stop.load(Ordering::Relaxed) {
        let frame = tap.take(POLL);
        video.take_up();
        if let Some(frame) = frame {
            video.push(&frame)?;
            tap.recycle(frame);
        }
        if video.take_is_over() {
            video.end_take(tap)?;
        }
    }
    Ok(())
}

impl ReplayRecorder {
    /// The camera the buffer keeps and takes record, or none. While a
    /// recording is asked for or running nothing changes.
    pub fn set_camera(&self, camera: Option<CameraFeed>) {
        let state = *self
            .shared
            .rec_state
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if state != RecordingState::Idle {
            return;
        }
        let controls = &self.shared.camera;
        let mut current = self.camera.lock().unwrap_or_else(|e| e.into_inner());
        if let (Some(worker), Some(feed)) = (current.as_ref(), &camera) {
            if worker.feed.same_as(feed) && !self.camera_failed() {
                return;
            }
        }
        // The one there was ends before its footage is forgotten.
        *current = None;
        controls.forget();
        *current = camera.and_then(|feed| CameraWorker::start(controls, self.shared.epoch, feed));
    }

    /// How late the camera arrives compared to the game; it also counts for a
    /// take already running.
    pub fn set_camera_delay_ms(&self, ms: i32) {
        self.shared.camera.delay_ms.store(ms, Ordering::Relaxed);
    }

    /// Whether the camera could not be recorded.
    pub fn camera_failed(&self) -> bool {
        self.shared.camera.failed.load(Ordering::Relaxed)
    }
}
