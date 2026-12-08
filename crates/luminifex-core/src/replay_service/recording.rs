//! The recording the user asked for: waiting for the buffer, opening the
//! file and collecting how it ended.

use std::path::Path;
use std::time::Duration;

use luminifex_domain::events::{outcome_event, AppEvent};
use luminifex_domain::recording::{
    RecorderStatus, RecordingInfo, RecordingState, DISK_START_MIN_BYTES,
};
use luminifex_domain::take::{RecordKind, RecordTarget};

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

    /// Whether a take is being recorded, or waiting to be.
    pub fn take_active(&self) -> bool {
        self.record_kind == RecordKind::Take
            && (self.recording_active() || self.waiting_to_record())
    }

    /// Starts or stops recording the session; `kind` is what a start makes.
    /// See [`RecordToggle`].
    pub fn toggle_record(&mut self, kind: RecordKind) -> RecordToggle {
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
            RecordToggle::Waiting => self.wait_for_buffer(kind),
            RecordToggle::NeedsBuffer => {}
        }
        decision
    }

    /// Whether the takes started from now on begin with what the buffer holds.
    pub fn set_take_from_replay(&mut self, on: bool) {
        self.take_from_replay = on;
        if let Some(recorder) = &self.recorder {
            recorder.set_take_from_replay(on);
        }
    }

    /// Recording starts as soon as the buffer is running.
    pub fn wait_for_buffer(&mut self, kind: RecordKind) {
        self.record_when_ready = true;
        self.record_kind = kind;
        self.voice.record_pressed();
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
        let target = self.new_target(folder);
        if let RecordTarget::Take(take) = &target {
            self.voice.take_began(take);
        }
        self.hand_over_camera();
        let started = self.recorder.as_ref().map(|r| r.start_recording(target));
        match started {
            Some(Ok(())) => self.emit(AppEvent::RecordingStarted),
            Some(Err(e)) => {
                luminifex_domain::log_warn!("recording not started: {e}");
                self.emit(AppEvent::RecordingFailed);
            }
            None => {}
        }
    }

    /// A new place in `folder` for what was asked for.
    fn new_target(&self, folder: &Path) -> RecordTarget {
        match self.record_kind {
            RecordKind::Movie => RecordTarget::Movie(self.machine.new_recording_path(folder)),
            RecordKind::Take => {
                // Named for when its footage begins, not for when it was asked.
                let held = self.recorder.as_ref().filter(|_| self.take_from_replay);
                let ago = held.map_or(0.0, |r| r.buffered_seconds());
                let ago = Duration::from_secs_f64(ago.max(0.0));
                RecordTarget::Take(self.machine.new_take_folder(folder, ago))
            }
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
                luminifex_domain::log_warn!("recording ended with an error: {e}");
            }
            if let Ok(clip) = &outcome.result {
                if !outcome.continues {
                    self.voice.take_saved(clip);
                }
                self.last_saved = Some(clip.path.clone());
            }
            if let Some(event) = outcome_event(outcome.reason, outcome.result.is_ok()) {
                self.emit(event);
            }
        }
    }
}
