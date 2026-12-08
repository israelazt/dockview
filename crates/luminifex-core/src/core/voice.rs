//! The app's side of the voice cleaning: which microphone the next take or
//! clip keeps, handing the saved ones to the `VoiceService` and what the
//! interface is told.

use std::time::Instant;

use luminifex_domain::voice_clean::{effective_mic, CleanOptions, MicChoice, Readiness, VoiceView};

use super::*;

impl Core {
    /// Looks for Dictifex when the program starts.
    pub(super) fn start_voice(&mut self) {
        if !self.cli.ui_preview {
            self.voice.refresh();
        }
    }

    fn mic_choice(&self) -> MicChoice {
        effective_mic(self.settings.voice.mic, self.voice.readiness())
    }

    /// Tells the replay service how the voice of what is asked for now is to
    /// be cleaned, if at all: it counts as it is when the button is pressed.
    pub(super) fn hand_voice_to_replay(&mut self) {
        let clean = (self.mic_choice() == MicChoice::Dictifex).then_some(self.settings.voice.clean);
        self.replay.set_voice_cleaning(clean);
    }

    /// Per-tick work: what was saved goes to the queue, and the queue moves.
    pub(super) fn poll_voice(&mut self, now: Instant) {
        for (folder, options) in self.replay.take_cleanings() {
            self.voice.enqueue(folder, options);
        }
        self.voice.tick(now);
        let events = self.voice.take_events();
        self.events.extend(events);
    }

    /// The selector of the Creator. Dictifex is only chosen if there is one to
    /// use; if not, the user is told how to get it.
    pub(super) fn set_mic_choice(&mut self, choice: MicChoice) {
        if choice == MicChoice::Dictifex {
            match self.voice.check_now() {
                Readiness::Ready(_) => {}
                Readiness::Old(_) => return self.emit(AppEvent::DictifexOld),
                Readiness::Missing => return self.emit(AppEvent::DictifexMissing),
            }
        }
        self.settings.voice.mic = choice;
    }

    pub(super) fn set_clean_options(&mut self, options: CleanOptions) {
        self.settings.voice.clean = options;
    }

    pub(super) fn voice_view(&self) -> VoiceView {
        VoiceView {
            mic: self.mic_choice(),
            readiness: self.voice.readiness(),
            progress: self.voice.progress(),
        }
    }
}
