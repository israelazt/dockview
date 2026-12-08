//! Clips: the newest footage, saved in the background, and showing what was
//! saved.

use std::path::Path;

use luminifex_domain::events::AppEvent;
use luminifex_domain::log::Level;
use luminifex_domain::recording::{clip_report, SaveHandle};
use luminifex_domain::take::RecordKind;

use super::ReplayService;

impl ReplayService {
    /// Saves the last `seconds` in `folder`, in the background: one file for a
    /// movie, a folder with the parts for a take.
    pub fn save_clip(&mut self, folder: &Path, seconds: f64, kind: RecordKind) {
        if self.saving.is_some() {
            return;
        }
        if self.recorder.is_none() {
            self.emit(AppEvent::ReplayIsOff);
            return;
        }
        if !self.machine.create_folder(folder) {
            self.emit(AppEvent::ClipFailed);
            return;
        }
        self.voice.clip_asked(kind == RecordKind::Take);
        let machine = &self.machine;
        self.saving = self.recorder.as_ref().map(|r| match kind {
            RecordKind::Movie => r.save(seconds, machine.new_clip_path(folder)),
            RecordKind::Take => r.save_take(seconds, machine.new_clip_folder(folder)),
        });
        self.emit(AppEvent::ClipSaving);
    }

    /// Whether the next clips by parts also get a movie ready to share.
    pub fn set_ready_clip(&self, on: bool) {
        if let Some(recorder) = &self.recorder {
            recorder.set_ready_clip(on);
        }
    }

    /// Whether a clip is being written.
    pub fn saving(&self) -> bool {
        self.saving.is_some()
    }

    /// Opens Explorer on the newest file saved this session, or on `folder`
    /// when there is none (or it was moved).
    pub fn show_saved(&self, folder: &Path) {
        self.machine.show_saved(self.last_saved.as_deref(), folder);
    }

    /// Reports the clip being written once it is done.
    pub(super) fn collect_clip(&mut self) {
        if let Some(result) = self.saving.as_ref().and_then(SaveHandle::poll) {
            self.saving = None;
            match clip_report(&result) {
                (Level::Info, line) => luminifex_domain::log_info!("{line}"),
                (_, line) => luminifex_domain::log_warn!("{line}"),
            }
            match result {
                Ok(clip) => {
                    self.voice.clip_saved(&clip);
                    self.last_saved = Some(clip.path);
                    self.emit(if clip.ready_failed {
                        AppEvent::ReadyClipFailed
                    } else {
                        AppEvent::ClipSaved
                    });
                }
                Err(_) => self.emit(AppEvent::ClipFailed),
            }
        }
    }
}
