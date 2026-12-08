//! Which of the saved takes and clips have their voice cleaned. The choice is
//! the one in force when "record" or "save clip" was pressed; changing it
//! afterwards is for the next one.

use std::path::{Path, PathBuf};

use luminifex_domain::recording::SavedClip;
use luminifex_domain::voice_clean::CleanOptions;

use super::ReplayService;

#[derive(Default)]
pub(super) struct VoiceAsk {
    /// What a press from now on gets.
    now: Option<CleanOptions>,
    /// What the recording waiting to start got.
    waiting: Option<CleanOptions>,
    /// The takes being recorded that are to be cleaned.
    takes: Vec<(PathBuf, CleanOptions)>,
    /// What the clip being written got.
    clip: Option<CleanOptions>,
    /// Saved and not yet handed over: the folder of each and how to clean it.
    ready: Vec<(PathBuf, CleanOptions)>,
}

impl VoiceAsk {
    pub(super) fn record_pressed(&mut self) {
        self.waiting = self.now;
    }

    /// The take that was waiting begins in `folder`.
    pub(super) fn take_began(&mut self, folder: &Path) {
        if let Some(options) = self.waiting {
            self.takes.push((folder.to_owned(), options));
        }
    }

    pub(super) fn clip_asked(&mut self, by_parts: bool) {
        self.clip = self.now.filter(|_| by_parts);
    }

    /// A take ended well. `saved.path` is the game's video, inside its folder.
    pub(super) fn take_saved(&mut self, saved: &SavedClip) {
        let Some(folder) = saved.path.parent() else {
            return;
        };
        if let Some(at) = self.takes.iter().position(|(f, _)| f == folder) {
            let take = self.takes.remove(at);
            if saved.mic {
                self.ready.push(take);
            }
        }
    }

    /// A clip was saved; only one by parts has a microphone of its own.
    pub(super) fn clip_saved(&mut self, saved: &SavedClip) {
        let asked = self.clip.take();
        if let (Some(options), Some(folder), true) = (asked, saved.path.parent(), saved.mic) {
            self.ready.push((folder.to_owned(), options));
        }
    }
}

impl ReplayService {
    /// How the voice of what is asked for from now on is cleaned, if at all.
    pub fn set_voice_cleaning(&mut self, clean: Option<CleanOptions>) {
        self.voice.now = clean;
    }

    /// The takes and clips saved since the last call whose voice is to be
    /// cleaned.
    pub fn take_cleanings(&mut self) -> Vec<(PathBuf, CleanOptions)> {
        std::mem::take(&mut self.voice.ready)
    }
}
