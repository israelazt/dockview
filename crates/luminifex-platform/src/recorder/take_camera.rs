//! The camera in a take: what the take and the camera's thread tell each other
//! while that thread writes `camara.mp4`. Whatever goes wrong with the camera,
//! the rest of the take goes on.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use luminifex_domain::take::{TakeTrack, TrackKind};

use super::camera_feed::CameraControls;
use crate::encode::EncodeSettings;

/// The take has no first instant yet.
const NOT_YET: i64 = i64::MIN;
/// How long closing waits for the camera's video.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
/// How often closing looks whether it is done.
const CLOSE_POLL: Duration = Duration::from_millis(5);

/// What the camera's thread and the take share.
pub(super) struct CameraLink {
    folder: PathBuf,
    /// The take's first instant on the shared timeline.
    origin: AtomicI64,
    tracks: Mutex<Vec<TakeTrack>>,
    /// Since when the take wants no more pictures.
    over: OnceLock<Instant>,
    done: AtomicBool,
    controls: Arc<CameraControls>,
}

impl CameraLink {
    fn new(controls: &Arc<CameraControls>, folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
            origin: AtomicI64::new(NOT_YET),
            tracks: Mutex::new(Vec::new()),
            over: OnceLock::new(),
            done: AtomicBool::new(false),
            controls: Arc::clone(controls),
        }
    }

    pub(super) fn folder(&self) -> &Path {
        &self.folder
    }

    /// Says when the take begins: the camera's video starts counting there.
    pub(super) fn publish_origin(&self, origin: i64) {
        self.origin.store(origin, Ordering::SeqCst);
    }

    pub(super) fn origin(&self) -> Option<i64> {
        Some(self.origin.load(Ordering::SeqCst)).filter(|&o| o != NOT_YET)
    }

    pub(super) fn is_over(&self) -> bool {
        self.over.get().is_some()
    }

    /// Whether a picture that arrived at `at` is still the take's.
    pub(super) fn wants(&self, at: Instant) -> bool {
        self.over.get().is_none_or(|&over| at <= over)
    }

    /// The camera's videos of this take are closed.
    pub(super) fn close(&self) {
        self.done.store(true, Ordering::SeqCst);
    }

    pub(super) fn add(&self, track: TakeTrack) {
        self.tracks
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(track);
    }

    /// The newest video now ends `ms` after the take began.
    pub(super) fn lasts_until(&self, ms: u64) {
        let mut tracks = self.tracks.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(track) = tracks.last_mut() {
            track.duration_ms = ms.saturating_sub(track.start_ms);
        }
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
    link: Arc<CameraLink>,
}

impl TakeCamera {
    /// Asks the camera's thread to record the take in `folder` once it begins;
    /// `None` with no camera.
    pub(super) fn start(controls: &Arc<CameraControls>, folder: &Path) -> Option<Self> {
        if !controls.running.load(Ordering::SeqCst) {
            return None;
        }
        let link = Arc::new(CameraLink::new(controls, folder));
        *controls.take.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::clone(&link));
        Some(Self { link })
    }

    pub(super) fn link(&self) -> Arc<CameraLink> {
        Arc::clone(&self.link)
    }

    /// Tells the thread the take is over, without waiting for it.
    pub(super) fn request_stop(&self) {
        // The first request says when the take ended.
        let _ = self.link.over.set(Instant::now());
    }

    /// Ends the camera's video, waiting a while for it; what it published by
    /// then is what the take gets.
    pub(super) fn finish(self) {
        self.request_stop();
        let deadline = Instant::now() + CLOSE_TIMEOUT;
        let running = &self.link.controls.running;
        while !self.link.done.load(Ordering::SeqCst)
            && running.load(Ordering::SeqCst)
            && Instant::now() < deadline
        {
            thread::sleep(CLOSE_POLL);
        }
        if !self.link.done.load(Ordering::SeqCst) {
            luminifex_domain::log_warn!("the camera's video did not close in time");
        }
    }
}

pub(super) fn camera_track(file: &Path, start_ms: u64, settings: &EncodeSettings) -> TakeTrack {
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
        made_with: None,
    }
}
