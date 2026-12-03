//! The camera in a take: a thread of its own that compresses the camera's
//! pictures into `camara.mp4`, on the same zero of time as the game's video.
//! Whatever goes wrong here, the rest of the take goes on.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::encode::{sequence_header, tight_nv12, EncodeSettings, H264Encoder};
use crate::mf::MfSession;
use crate::recording::ActiveRecording;
use crate::worker::Worker;
use dockview_domain::camera::CameraFeed;
use dockview_domain::encoded::EncodedFrame;
use dockview_domain::frame::{Frame, FrameSlot, FrameTap, PixelFormat};
use dockview_domain::pcm::PcmRing;
use dockview_domain::recording::part_path;
use dockview_domain::take::{TakeTrack, TrackKind, CAMERA_VIDEO};

use super::{ReplayRecorder, POLL, TAP_CAPACITY};

/// The take has no first instant yet.
const NOT_YET: i64 = i64::MIN;
/// How long closing waits for the camera's thread.
const STOP_TIMEOUT: Duration = Duration::from_secs(2);
/// A picture no older than this (200 ms) when the take begins opens the video.
const FRESH: i64 = 2_000_000;
/// 100 ns units per millisecond.
const MILLISECOND: i64 = 10_000;

/// What the recorder's handle sets about the camera, and what it reads back.
#[derive(Default)]
pub(super) struct CameraControls {
    /// The camera of the next take, if it has one.
    next: Mutex<Option<CameraFeed>>,
    delay_ms: AtomicI32,
    /// The camera of the take could not be recorded.
    failed: AtomicBool,
}

impl CameraControls {
    fn fail(&self, why: &str) {
        dockview_domain::log_warn!("the camera is not recorded: {why}");
        self.failed.store(true, Ordering::Relaxed);
    }
}

/// What the camera's thread and the take share.
pub(super) struct CameraLink {
    /// The take's first instant on the shared timeline.
    origin: AtomicI64,
    tracks: Mutex<Vec<TakeTrack>>,
    done: AtomicBool,
    controls: Arc<CameraControls>,
}

impl CameraLink {
    fn new(controls: &Arc<CameraControls>) -> Self {
        Self {
            origin: AtomicI64::new(NOT_YET),
            tracks: Mutex::new(Vec::new()),
            done: AtomicBool::new(false),
            controls: Arc::clone(controls),
        }
    }

    /// Says when the take begins: the camera's video starts counting there.
    pub(super) fn publish_origin(&self, origin: i64) {
        self.origin.store(origin, Ordering::SeqCst);
    }

    fn origin(&self) -> Option<i64> {
        Some(self.origin.load(Ordering::SeqCst)).filter(|&o| o != NOT_YET)
    }

    /// The videos of the camera so far.
    pub(super) fn tracks(&self) -> Vec<TakeTrack> {
        self.tracks
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// How late the camera arrives compared to the game.
    pub(super) fn delay_ms(&self) -> i32 {
        self.controls.delay_ms.load(Ordering::Relaxed)
    }
}

/// The camera of the take being recorded, from the request to its end.
pub(super) struct TakeCamera {
    worker: Worker,
    link: Arc<CameraLink>,
    slot: Arc<FrameSlot>,
}

impl TakeCamera {
    /// Starts waiting for the take in `folder` to begin; `None` with no
    /// camera. `epoch` is the zero of the shared timeline.
    pub(super) fn start(
        controls: &Arc<CameraControls>,
        folder: &Path,
        epoch: Instant,
    ) -> Option<Self> {
        let feed = controls
            .next
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        let link = Arc::new(CameraLink::new(controls));
        let tap = Arc::new(FrameTap::new(TAP_CAPACITY));
        let slot = Arc::clone(&feed.slot);
        slot.set_tap(Some(Arc::clone(&tap)));
        let job = Job {
            folder: folder.to_owned(),
            epoch,
            feed,
            link: Arc::clone(&link),
        };
        let mut worker = Worker::new(STOP_TIMEOUT);
        let started = worker.spawn("take-camera", move |stop| {
            if let Err(e) = record(&tap, &job, stop) {
                job.link.controls.fail(&e);
            }
            job.link.done.store(true, Ordering::SeqCst);
        });
        if !started {
            slot.set_tap(None);
            controls.fail("its thread could not be started");
            return None;
        }
        Some(Self { worker, link, slot })
    }

    pub(super) fn link(&self) -> Arc<CameraLink> {
        Arc::clone(&self.link)
    }

    /// Tells the thread to end, without waiting for it.
    pub(super) fn request_stop(&self) {
        self.worker.request_stop();
    }

    /// Ends the camera's video, waiting a while for it; what it published by
    /// then is what the take gets.
    pub(super) fn finish(self) {
        let Self { worker, link, slot } = self;
        worker.request_stop();
        slot.set_tap(None);
        drop(worker);
        if !link.done.load(Ordering::SeqCst) {
            dockview_domain::log_warn!("the camera's video did not close in time");
        }
    }
}

/// What the camera's thread is given.
struct Job {
    folder: PathBuf,
    /// The zero of the shared timeline.
    epoch: Instant,
    feed: CameraFeed,
    link: Arc<CameraLink>,
}

impl Job {
    /// When `frame` arrived, on the shared timeline.
    fn ticks(&self, frame: &Frame) -> i64 {
        (frame
            .arrived
            .saturating_duration_since(self.epoch)
            .as_nanos()
            / 100) as i64
    }
}

/// The thread: waits for the take to begin and compresses the pictures into
/// the video.
fn record(tap: &FrameTap, job: &Job, stop: &AtomicBool) -> Result<(), String> {
    let mut video = CameraVideo::new(job)?;
    let result = follow(tap, job, stop, &mut video);
    // What was written stays, whether it ended well or not.
    let closed = video.close();
    result.and(closed)
}

/// Takes the pictures until told to stop. Of those from before the take only
/// the newest is kept, to open the video with it.
fn follow(
    tap: &FrameTap,
    job: &Job,
    stop: &AtomicBool,
    video: &mut CameraVideo,
) -> Result<(), String> {
    let mut held: Option<Frame> = None;
    loop {
        let stopping = stop.load(Ordering::Relaxed);
        let mut frame = tap.take(POLL);
        let origin = job.link.origin();
        let early = frame.take_if(|f| origin.is_none_or(|o| job.ticks(f) <= o));
        if let Some(early) = early {
            if let Some(old) = held.replace(early) {
                tap.recycle(old);
            }
            if !stopping {
                continue;
            }
        }
        if let Some(origin) = origin {
            video.origin = origin;
            if let Some(first) = held.take() {
                if origin - job.ticks(&first) <= FRESH {
                    video.push(&first, origin)?;
                }
                tap.recycle(first);
            }
            if let Some(frame) = frame {
                video.push(&frame, job.ticks(&frame))?;
                tap.recycle(frame);
            }
        }
        if stopping {
            return Ok(());
        }
    }
}

/// The camera's encoder and the file being written. A change of size closes the
/// file and goes on in another.
struct CameraVideo<'a> {
    job: &'a Job,
    /// The take's first instant, once it is known.
    origin: i64,
    encoder: Option<(H264Encoder, EncodeSettings)>,
    file: Option<ActiveRecording>,
    /// Which video of the camera comes next (1 is the first).
    part: u32,
    /// The newest timestamp given to an encoder.
    last: i64,
    scratch: Vec<u8>,
    /// Dropped last, after the encoder and the file.
    session: MfSession,
}

impl<'a> CameraVideo<'a> {
    fn new(job: &'a Job) -> Result<Self, String> {
        Ok(Self {
            job,
            origin: NOT_YET,
            encoder: None,
            file: None,
            part: 1,
            last: i64::MIN,
            scratch: Vec::new(),
            session: MfSession::start().map_err(|e| e.message())?,
        })
    }

    /// Compresses `frame` as the picture of the instant `at`. One that is not
    /// later than the last is left out.
    fn push(&mut self, frame: &Frame, at: i64) -> Result<(), String> {
        if at <= self.last {
            return Ok(());
        }
        if frame.format != PixelFormat::Nv12 {
            return Err("only NV12 video can be recorded".into());
        }
        let wanted = EncodeSettings {
            width: frame.width,
            height: frame.height,
            fps: self.job.feed.fps,
            bitrate_bps: self.job.feed.bitrate_mbps.saturating_mul(1_000_000),
        };
        if self.encoder.as_ref().is_none_or(|(_, now)| *now != wanted) {
            self.close()?;
            let encoder = H264Encoder::new(&self.session, &wanted).map_err(|e| e.message())?;
            self.encoder = Some((encoder, wanted));
        }
        let Some((encoder, _)) = self.encoder.as_mut() else {
            return Ok(());
        };
        let encoded = encoder
            .encode(tight_nv12(frame, &mut self.scratch), at)
            .map_err(|e| e.message())?;
        self.last = at;
        encoded.iter().try_for_each(|e| self.write(e))
    }

    /// Writes a compressed picture; a file begins at a keyframe.
    fn write(&mut self, encoded: &EncodedFrame) -> Result<(), String> {
        match self.file.as_mut() {
            Some(file) => file.write_frame(encoded)?,
            None if encoded.keyframe => self.begin(encoded)?,
            None => return Ok(()),
        }
        let Some(file) = &self.file else {
            return Ok(());
        };
        let end = millis(file.video_end() - self.origin);
        let mut tracks = self
            .job
            .link
            .tracks
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(track) = tracks.last_mut() {
            track.duration_ms = end.saturating_sub(track.start_ms);
        }
        Ok(())
    }

    fn begin(&mut self, first: &EncodedFrame) -> Result<(), String> {
        let Some((encoder, settings)) = &self.encoder else {
            return Ok(());
        };
        let header = encoder.output_type().ok().and_then(|t| sequence_header(&t));
        let path = part_path(&self.job.folder.join(CAMERA_VIDEO), self.part);
        let file =
            ActiveRecording::begin(&self.session, &path, settings, header.as_deref(), 0, first)?;
        let start = millis(first.timestamp - self.origin);
        self.job
            .link
            .tracks
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(camera_track(&path, start, settings));
        self.file = Some(file);
        Ok(())
    }

    /// Ends the encoder and the file being written, if any.
    fn close(&mut self) -> Result<(), String> {
        let left = match self.encoder.as_mut() {
            Some((encoder, _)) => encoder.flush().map_err(|e| e.message()),
            None => Ok(Vec::new()),
        };
        let written = left.and_then(|frames| frames.iter().try_for_each(|e| self.write(e)));
        self.encoder = None;
        let Some(file) = self.file.take() else {
            return written;
        };
        self.part += 1;
        let silence = PcmRing::new(0.0);
        let finished = file.finish(&silence, &silence).map(drop);
        written.and(finished)
    }
}

fn millis(ticks: i64) -> u64 {
    (ticks.max(0) / MILLISECOND) as u64
}

fn camera_track(file: &Path, start_ms: u64, settings: &EncodeSettings) -> TakeTrack {
    TakeTrack {
        kind: TrackKind::CameraVideo,
        file: file
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
        start_ms,
        duration_ms: 0,
        offset_ms: 0,
        width: Some(settings.width),
        height: Some(settings.height),
        fps: Some(settings.fps),
        bitrate_mbps: Some(settings.bitrate_bps / 1_000_000),
        sample_rate: None,
        channels: None,
    }
}

impl ReplayRecorder {
    /// The camera of the next take, or none.
    pub fn set_camera(&self, camera: Option<CameraFeed>) {
        let controls = &self.shared.camera;
        controls.failed.store(false, Ordering::Relaxed);
        *controls.next.lock().unwrap_or_else(|e| e.into_inner()) = camera;
    }

    /// How late the camera arrives compared to the game; it also counts for a
    /// take already running.
    pub fn set_camera_delay_ms(&self, ms: i32) {
        self.shared.camera.delay_ms.store(ms, Ordering::Relaxed);
    }

    /// Whether the camera of the take could not be recorded.
    pub fn camera_failed(&self) -> bool {
        self.shared.camera.failed.load(Ordering::Relaxed)
    }
}
