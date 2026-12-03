//! The camera of a take, as the buffer is told of it.

use dockview_domain::camera::CameraFeed;
use dockview_domain::events::AppEvent;
use dockview_domain::take::RecordKind;

use super::ReplayService;

/// The camera asked for the next take.
#[derive(Default)]
pub(super) struct CameraAsk {
    feed: Option<CameraFeed>,
    /// Whether the user was told this take's camera failed.
    failure_told: bool,
}

impl ReplayService {
    /// The camera the next take records, or none.
    pub fn set_take_camera(&mut self, camera: Option<CameraFeed>) {
        self.camera.feed = camera;
    }

    /// Tells the buffer, if it is on, how late the camera arrives.
    pub fn set_camera_delay_ms(&self, ms: i32) {
        if let Some(recorder) = &self.recorder {
            recorder.set_camera_delay_ms(ms);
        }
    }

    /// Tells the buffer the camera of the take that is about to start.
    pub(super) fn hand_over_camera(&mut self) {
        if self.record_kind != RecordKind::Take {
            return;
        }
        if let Some(recorder) = &self.recorder {
            recorder.set_camera(self.camera.feed.clone());
            self.camera.failure_told = false;
        }
    }

    /// Says, once for each take, that its camera could not be recorded.
    pub(super) fn watch_camera(&mut self) {
        let failed = self.recorder.as_ref().is_some_and(|r| r.camera_failed());
        if failed && !self.camera.failure_told {
            self.camera.failure_told = true;
            self.emit(AppEvent::TakeCameraFailed);
        }
    }
}
