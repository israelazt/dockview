//! The camera in `Core`: when it is open (R13), what is said about it and what
//! the user asks of it.

use luminifex_domain::camera::{step_delay, CameraFeed, CameraState, CameraView, CAMERA_MBPS};
use luminifex_domain::sources::CaptureStatus;

use super::*;

impl Core {
    /// The chosen camera's position among the cards plugged in.
    fn camera_index(&self) -> Option<usize> {
        let link = self.settings.camera_device.as_deref()?;
        self.sources
            .video_devices
            .iter()
            .position(|d| d.symbolic_link == link)
    }

    /// Whether the main source or a running scene has the card `link`.
    fn camera_taken(&self, link: &str) -> bool {
        let main = !self.sources.idle
            && self.sources.source_kind == SourceKind::Capture
            && self
                .sources
                .video_index
                .and_then(|i| self.sources.video_devices.get(i))
                .is_some_and(|d| d.symbolic_link == link);
        main || self.scenes.uses_capture(link)
    }

    /// The card to have open as the camera right now, if any (R13): chosen,
    /// plugged in, looked at in the Creator or being recorded in a take, and
    /// not in another source's hands.
    fn camera_wanted(&self) -> Option<String> {
        if self.cli.ui_preview || self.cli.test_pattern {
            return None;
        }
        let looked_at = self.base_mode() == AppMode::Creator && !self.view.window_hidden;
        if !looked_at && !self.replay.take_active() {
            return None;
        }
        self.camera_index()?;
        let link = self.settings.camera_device.clone()?;
        (!self.camera_taken(&link)).then_some(link)
    }

    /// Closes the camera if what is open is not what is wanted.
    pub(super) fn release_camera(&mut self) {
        let wanted = self.camera_wanted();
        if self.camera.link() != wanted.as_deref() {
            self.camera.close();
        }
    }

    /// Opens the wanted camera if it is not open.
    pub(super) fn open_camera(&mut self) {
        if let Some(link) = self.camera_wanted() {
            if !self.camera.holds(&link) {
                self.camera.open(&*self.sources.machine, &link);
            }
        }
    }

    pub(super) fn maintain_camera(&mut self, now: Instant) {
        self.camera.maintain(now, &*self.sources.machine);
    }

    pub(super) fn camera_view(&self) -> CameraView {
        let device = self.camera_index();
        let state = match self.settings.camera_device.as_deref() {
            None => CameraState::None,
            Some(_) if device.is_none() => CameraState::Absent,
            Some(link) if self.camera_taken(link) => CameraState::Busy,
            // Not open yet is on its way.
            Some(_) => match self.camera.status() {
                None | Some(CaptureStatus::Starting) => CameraState::Starting,
                Some(CaptureStatus::Running { .. }) => CameraState::Live,
                Some(_) => CameraState::NoSignal,
            },
        };
        CameraView {
            state,
            device,
            show: self.settings.camera_view,
            delay_ms: self.settings.camera_delay_ms,
        }
    }

    /// The chosen camera as the buffer is given it, whatever its state: if it
    /// comes back it is recorded.
    fn camera_feed(&self) -> Option<CameraFeed> {
        let link = self.settings.camera_device.as_deref()?;
        Some(CameraFeed {
            slot: Arc::clone(self.camera.slot()),
            fps: self.camera.fps(link),
            bitrate_mbps: CAMERA_MBPS,
        })
    }

    /// The buffer keeps the chosen camera while the Creator's rules apply, for
    /// its clips (D17). Nothing changes during a recording.
    pub(super) fn sync_camera_feed(&mut self) {
        if self.replay.recording_active() || self.replay.waiting_to_record() {
            return;
        }
        let creator = self.base_mode() == AppMode::Creator;
        let feed = self.camera_feed().filter(|_| creator);
        self.replay.keep_camera(feed);
    }

    /// Whether the chosen camera, if there is one, gives no picture now.
    pub(super) fn camera_without_picture(&self) -> bool {
        let view = self.camera_view();
        view.chosen() && view.state != CameraState::Live
    }

    /// Gives the take about to start the chosen camera, and says when it gives
    /// no picture.
    pub(super) fn hand_camera_to_take(&mut self) {
        self.replay.set_take_camera(self.camera_feed());
        let missing = self.camera_without_picture();
        self.take_watching.camera_missing_told = missing;
        if missing {
            self.emit(AppEvent::TakeWithoutCamera);
        }
    }

    /// What a take's videos take, in megabits per second.
    pub(super) fn take_video_mbps(&self) -> u32 {
        let camera = if self.camera_view().chosen() {
            CAMERA_MBPS
        } else {
            0
        };
        self.settings.replay_bitrate_mbps + camera
    }

    /// What the controls ask about the camera.
    pub(super) fn apply_camera(&mut self, action: Action) {
        match action {
            Action::SelectCamera(index) => self.select_camera(index),
            Action::ToggleCameraView => {
                self.settings.camera_view = !self.settings.camera_view;
                self.settings_changed();
            }
            Action::CameraDelay(steps) => {
                self.settings.camera_delay_ms = step_delay(self.settings.camera_delay_ms, steps);
                self.replay
                    .set_camera_delay_ms(self.settings.camera_delay_ms);
                self.settings_changed();
            }
            _ => {}
        }
    }

    /// Chooses the card at `index` as the camera, or none. Not during a take.
    fn select_camera(&mut self, index: Option<usize>) {
        if self.replay.take_active() {
            self.emit(AppEvent::StopRecordingFirst);
            return;
        }
        self.settings.camera_device = index
            .and_then(|i| self.sources.video_devices.get(i))
            .map(|d| d.symbolic_link.clone());
        self.camera.close();
        self.open_camera();
        // With a camera the replay takes more memory.
        self.apply_replay_length();
        self.settings_changed();
    }
}
