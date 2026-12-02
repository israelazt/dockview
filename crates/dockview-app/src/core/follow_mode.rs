//! What changing mode does to what is running (the rules R1-R10 of
//! `docs/CREATOR_PLAN.md`): the Creator shows the main source clean, and
//! nothing changes while the output is being streamed, recorded or saved.

use super::*;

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
        self.sync_scene_to_mode();
    }

    /// Says what is worth knowing on coming from `before` into the base mode.
    pub(super) fn announce_mode(&mut self, before: AppMode) {
        if self.cli.ui_preview || self.base_mode() == before {
            return;
        }
        if self.base_mode() == AppMode::Creator
            && self.settings.active_scene.is_some()
            && !self.view.scene_paused
        {
            self.emit(AppEvent::CreatorShowsOutput);
        }
    }

    /// The Creator shows the main source alone: the active scene is stopped
    /// there and run again outside it (R6). The saved choice of scene stays.
    fn sync_scene_to_mode(&mut self) {
        if self.output_in_use() {
            return;
        }
        let clean = self.base_mode() == AppMode::Creator;
        if clean && !self.view.scene_paused && self.settings.active_scene.is_some() {
            self.pause_scene();
        } else if !clean && self.view.scene_paused {
            self.restore_scene();
        }
    }

    fn pause_scene(&mut self) {
        self.finish_transition();
        self.stop_scene();
        self.resume_main();
        self.set_capture_exclusion(self.wants_exclusion());
        self.view.scene_paused = true;
    }

    /// Runs the active scene again without touching the main source; a scene
    /// with nothing in it stops it.
    fn restore_scene(&mut self) {
        self.view.scene_paused = false;
        let Some(scene) = self
            .settings
            .active_scene
            .and_then(|i| self.settings.scenes.get(i).cloned())
        else {
            return;
        };
        if scene.layers.is_empty() {
            self.stop_main();
        } else {
            self.run_scene(&scene);
        }
    }
}
