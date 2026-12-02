//! The recording the user asked for: waiting for the buffer, opening the
//! file and collecting how it ended.

use std::path::Path;

use dockview_domain::events::{outcome_event, AppEvent};
use dockview_domain::recording::{
    RecorderStatus, RecordingInfo, RecordingState, DISK_START_MIN_BYTES,
};
use dockview_domain::take::RecordTarget;

use super::{decide_toggle, RecordToggle, ReplayService};

impl ReplayService {
    /// What the recording is doing, or `None` while the buffer is off.
    pub fn recording_info(&self) -> Option<RecordingInfo> {
        self.recorder.as_ref().map(|r| r.recording())
    }

    /// Whether a recording is running (or starting).
    pub fn recording_active(&self) -> bool {
        self.recording_info()
            .is_some_and(|info| info.state != RecordingState::Idle)
    }

    /// Whether recording was asked for and is waiting for the buffer.
    pub fn waiting_to_record(&self) -> bool {
        self.record_when_ready
    }

    /// Starts or stops recording the session. See [`RecordToggle`].
    pub fn toggle_record(&mut self) -> RecordToggle {
        let decision = decide_toggle(
            self.recording_active(),
            self.record_when_ready,
            self.is_on(),
        );
        match decision {
            RecordToggle::Stopped => {
                if let Some(recorder) = &self.recorder {
                    recorder.stop_recording();
                }
            }
            RecordToggle::WaitCancelled => self.record_when_ready = false,
            RecordToggle::Waiting => self.record_when_ready = true,
            RecordToggle::NeedsBuffer => {}
        }
        decision
    }

    /// Recording starts as soon as the buffer is running.
    pub fn wait_for_buffer(&mut self) {
        self.record_when_ready = true;
    }

    /// Opens the file once the recorder is running.
    pub(super) fn begin_recording(&mut self, folder: &Path) {
        let Some(recorder) = &self.recorder else {
            self.record_when_ready = false;
            return;
        };
        match recorder.status() {
            RecorderStatus::Recording => {}
            RecorderStatus::Starting => return, // keep waiting
            RecorderStatus::Unsupported(_) | RecorderStatus::Failed(_) => {
                self.record_when_ready = false;
                self.emit(AppEvent::RecordingFailed);
                return;
            }
        }
        self.record_when_ready = false;
        if self
            .machine
            .disk_free_bytes(folder)
            .is_some_and(|free| free < DISK_START_MIN_BYTES)
        {
            self.emit(AppEvent::RecordingNoSpace);
            return;
        }
        let path = self.machine.new_recording_path(folder);
        let started = self
            .recorder
            .as_ref()
            .map(|r| r.start_recording(RecordTarget::Movie(path)));
        match started {
            Some(Ok(())) => self.emit(AppEvent::RecordingStarted),
            Some(Err(e)) => {
                dockview_domain::log_warn!("recording not started: {e}");
                self.emit(AppEvent::RecordingFailed);
            }
            None => {}
        }
    }

    /// Reports the recordings that have ended since the last time.
    pub(super) fn collect_outcomes(&mut self) {
        let mut outcomes = Vec::new();
        if let Some(recorder) = &self.recorder {
            while let Some(outcome) = recorder.take_recording_result() {
                outcomes.push(outcome);
            }
        }
        for outcome in outcomes {
            if let Err(e) = &outcome.result {
                dockview_domain::log_warn!("recording ended with an error: {e}");
            }
            if let Ok(clip) = &outcome.result {
                self.last_saved = Some(clip.path.clone());
            }
            if let Some(event) = outcome_event(outcome.reason, outcome.result.is_ok()) {
                self.emit(event);
            }
        }
    }
}
