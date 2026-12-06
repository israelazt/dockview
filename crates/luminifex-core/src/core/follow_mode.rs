//! What changing mode does to what is running (the rules R1-R13 of
//! `docs/CREATOR_PLAN.md`): scenes are the Studio's, so the modes to play in
//! show the main source clean, and nothing changes while the output is being
//! streamed, recorded or saved. The replay runs for the modes that record, not
//! for the viewer.

use super::*;
use luminifex_domain::frame_feed::FrameFeed;

/// Whether the replay buffer should run (R3, R4): when the user wants it, in
/// every base mode but the viewer, where it only stays on if it already was
/// and the output is in use.
pub(super) fn replay_should_run(enabled: bool, base: AppMode, on: bool, in_use: bool) -> bool {
    enabled && (base != AppMode::Viewer || (on && in_use))
}

impl Core {
    /// The mode whose rules apply (R2): in Settings, the one it was opened
    /// from.
    pub(super) fn base_mode(&self) -> AppMode {
        match self.view.mode {
            AppMode::Settings => self.view.before_settings,
            mode => mode,
        }
    }

    /// Whether the output is in use (R3): while it is, changing mode does not
    /// change the picture.
    pub(super) fn output_in_use(&self) -> bool {
        self.stream.is_active()
            || self.replay.recording_active()
            || self.replay.waiting_to_record()
            || self.replay.saving()
    }

    /// Makes what runs match the mode. Called when the mode changes, at start
    /// and on every tick, for when the output becomes free.
    pub(super) fn follow_mode(&mut self) {
        if self.cli.ui_preview {
            return;
        }
        // First, as a scene about to run may need the camera's card (R13).
        self.release_camera();
        self.sync_scene_to_mode();
        // After the scene: the buffer reads the picture the mode shows.
        self.sync_feed_to_mode();
        self.sync_replay();
        self.open_camera();
        // Last, with the buffer on and the camera's real rate if it is open.
        self.sync_camera_feed();
    }

    /// Says what is worth knowing on coming from `before` into the base mode.
    pub(super) fn announce_mode(&mut self, before: AppMode) {
        if self.cli.ui_preview || self.base_mode() == before {
            return;
        }
        match self.base_mode() {
            AppMode::Creator if self.settings.active_scene.is_some() && !self.view.scene_paused => {
                self.emit(AppEvent::CreatorShowsOutput);
            }
            // The viewer has no microphone button: say it is still on (R5).
            AppMode::Viewer if self.replay.mic_on() => self.emit(AppEvent::MicStillOpen),
            _ => {}
        }
    }

    /// The modes to play in show the main source alone: the active scene is
    /// stopped there and run again in the Studio (R6). The saved choice of
    /// scene stays. A scene asked for on the command line is left as it is.
    fn sync_scene_to_mode(&mut self) {
        if self.output_in_use() || self.cli.pip.is_some() {
            return;
        }
        let clean = self.base_mode().is_player();
        if clean && !self.view.scene_paused && self.settings.active_scene.is_some() {
            self.pause_scene();
        } else if !clean && self.view.scene_paused {
            self.restore_scene();
        }
    }

    /// The buffer reads the source alone in the Creator and the output in the
    /// other modes (R11), changing without starting over.
    fn sync_feed_to_mode(&mut self) {
        if self.output_in_use() {
            return;
        }
        let clean = self.base_mode() == AppMode::Creator;
        if clean != self.view.clean_feed {
            self.set_clean_feed(clean);
        }
    }

    pub(super) fn set_clean_feed(&mut self, clean: bool) {
        self.view.clean_feed = clean;
        // The sound of the PC is cut first, so none of it is after the instant
        // the buffer notes as the start of the clean source (R14).
        self.route_audio();
        self.replay.set_feed(self.replay_feed());
    }

    /// The pictures the replay buffer reads.
    pub(super) fn replay_feed(&self) -> FrameFeed {
        if self.view.clean_feed {
            FrameFeed::Clean(Arc::clone(&self.sources.input_slot))
        } else {
            FrameFeed::Output(Arc::clone(&self.slot))
        }
    }

    fn pause_scene(&mut self) {
        self.finish_transition();
        self.stop_scene();
        self.resume_main();
        self.set_capture_exclusion(self.wants_exclusion());
        self.view.scene_paused = true;
    }

    /// Starting in a mode to play in: the saved scene gives its main source,
    /// if it is there, and waits for the Studio without a word.
    pub(super) fn start_with_scene_waiting(&mut self, index: usize) {
        let Some(scene) = self.settings.scenes.get(index).cloned() else {
            self.settings.active_scene = None;
            return;
        };
        let found = scene.base().is_none_or(|base| self.make_main(base));
        self.view.scene_paused = true;
        self.view.scene_base_missing = !found;
    }

    /// Runs the active scene again without touching the main source; a scene
    /// with nothing in it stops it. A scene that never got its main source is
    /// given it now.
    fn restore_scene(&mut self) {
        self.view.scene_paused = false;
        let base_missing = std::mem::take(&mut self.view.scene_base_missing);
        let Some(scene) = self
            .settings
            .active_scene
            .and_then(|i| self.settings.scenes.get(i).cloned())
        else {
            return;
        };
        if let Some(base) = scene.base().filter(|_| base_missing) {
            if !self.make_main(base) {
                self.emit(AppEvent::SceneMissing);
            }
        }
        if scene.layers.is_empty() {
            self.stop_main();
        } else {
            self.run_scene(&scene);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_replay_runs_when_wanted_and_in_the_viewer_only_while_in_use() {
        use AppMode::{Creator, Studio, Viewer};
        // (enabled, base, on, in use) -> runs
        for (case, runs) in [
            ((false, Creator, true, true), false),
            ((false, Studio, false, false), false),
            ((true, Creator, false, false), true),
            ((true, Studio, false, false), true),
            ((true, Viewer, false, false), false),
            ((true, Viewer, true, false), false),
            ((true, Viewer, false, true), false),
            ((true, Viewer, true, true), true),
        ] {
            let (enabled, base, on, in_use) = case;
            assert_eq!(
                replay_should_run(enabled, base, on, in_use),
                runs,
                "{case:?}"
            );
        }
    }
}
