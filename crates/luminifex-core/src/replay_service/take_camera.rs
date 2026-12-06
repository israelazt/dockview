//! The camera as the buffer is told of it: kept for clips and recorded in
//! takes.

use luminifex_domain::camera::CameraFeed;
use luminifex_domain::events::AppEvent;
use luminifex_domain::take::RecordKind;

use super::ReplayService;

/// The camera wanted and what the buffer has been told.
#[derive(Default)]
pub(super) struct CameraAsk {
    /// The camera of the next take.
    take: Option<CameraFeed>,
    /// What the buffer was last given; `None` before anything was.
    given: Option<Option<CameraFeed>>,
    /// Whether the user was told that what was last given failed.
    failure_told: bool,
}

impl CameraAsk {
    /// A new buffer has been told nothing.
    pub(super) fn forget_given(&mut self) {
        self.given = None;
    }

    fn was_given(&self, camera: &Option<CameraFeed>) -> bool {
        match (&self.given, camera) {
            (Some(Some(given)), Some(camera)) => given.same_as(camera),
            (Some(None), None) => true,
            _ => false,
        }
    }
}

impl ReplayService {
    /// The camera the next take records, or none.
    pub fn set_take_camera(&mut self, camera: Option<CameraFeed>) {
        self.camera.take = camera;
    }

    /// Gives the buffer, if it is on, the camera to keep, unless it has it.
    pub fn keep_camera(&mut self, camera: Option<CameraFeed>) {
        if !self.camera.was_given(&camera) {
            self.give_camera(camera);
        }
    }

    /// Tells the buffer, if it is on, how late the camera arrives.
    pub fn set_camera_delay_ms(&self, ms: i32) {
        if let Some(recorder) = &self.recorder {
            recorder.set_camera_delay_ms(ms);
        }
    }

    /// Tells the buffer the camera of the take that is about to start, even if
    /// it has it: one that failed is tried again.
    pub(super) fn hand_over_camera(&mut self) {
        if self.record_kind == RecordKind::Take {
            self.give_camera(self.camera.take.clone());
        }
    }

    fn give_camera(&mut self, camera: Option<CameraFeed>) {
        let Some(recorder) = &self.recorder else {
            return;
        };
        recorder.set_camera(camera.clone());
        self.camera.given = Some(camera);
        self.camera.failure_told = false;
    }

    /// Whether the camera the buffer was given could not be recorded.
    pub fn camera_failed(&self) -> bool {
        self.recorder.as_ref().is_some_and(|r| r.camera_failed())
    }

    /// Says, once for each camera given, that it could not be recorded.
    pub(super) fn watch_camera(&mut self) {
        let failed = self.camera_failed();
        if failed && !self.camera.failure_told {
            self.camera.failure_told = true;
            self.emit(AppEvent::TakeCameraFailed);
        }
    }
}
