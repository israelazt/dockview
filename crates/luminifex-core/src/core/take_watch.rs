//! What the take being recorded is missing, watched on every tick (D21).

use std::time::Instant;

use luminifex_domain::diagnostics::VideoState;
use luminifex_domain::recording::RecordingState;
use luminifex_domain::take_trouble::{TakeTroubles, TroubleWatch};

use super::*;

/// What is kept to watch a take.
#[derive(Default)]
pub(super) struct TakeWatching {
    watch: TroubleWatch,
    /// What counts right now.
    pub(super) troubles: TakeTroubles,
    /// The take was asked for with the camera giving no picture, which was
    /// said: until it gives one, that is not said again.
    pub(super) camera_missing_told: bool,
}

impl Core {
    pub(super) fn watch_take(&mut self, now: Instant) {
        let recording = self.replay.take_active()
            && self
                .replay
                .recording_info()
                .is_some_and(|info| info.state == RecordingState::Recording);
        if !recording {
            // A take that is over says nothing of what comes back.
            self.take_watching.watch.reset();
            self.take_watching.troubles = TakeTroubles::default();
            return;
        }
        let seen = self.missing_from_the_take();
        let counted = self.take_watching.watch.update(now, seen);
        let before = std::mem::replace(&mut self.take_watching.troubles, counted);
        self.say_changes(before, counted);
        if !seen.camera {
            self.take_watching.camera_missing_told = false;
        }
    }

    /// What the take is missing at this moment.
    fn missing_from_the_take(&self) -> TakeTroubles {
        TakeTroubles {
            game: self.sources.video_state() != VideoState::Running,
            // Turned off by hand it is not a trouble: the strip says so (D9).
            mic: self.replay.mic_lost(),
            camera: self.camera_without_picture() || self.replay.camera_failed(),
            // A take that goes without game sound by D11 was told as it began.
            game_sound: self.sources.audio_is_lost(),
            disk: self
                .replay
                .recording_info()
                .is_some_and(|info| info.low_disk),
        }
    }

    /// The microphone, the sound and the disk have notices of their own.
    fn say_changes(&mut self, before: TakeTroubles, now: TakeTroubles) {
        if now.game != before.game {
            self.emit(if now.game {
                AppEvent::TakeGameLost
            } else {
                AppEvent::TakeGameBack
            });
        }
        if now.camera == before.camera {
            return;
        }
        if !now.camera {
            self.emit(AppEvent::TakeCameraBack);
        } else if !self.take_watching.camera_missing_told && !self.replay.camera_failed() {
            self.emit(AppEvent::TakeCameraLost);
        }
    }
}
