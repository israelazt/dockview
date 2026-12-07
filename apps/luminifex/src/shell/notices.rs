//! The notices: what the core says happened, in words.

use luminifex_domain::i18n;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::take::media_files;
use luminifex_domain::view::MicState;
use luminifex_ui::arena::toast::ToastKind;

use super::present::toast_for;
use super::Shell;

impl Shell {
    /// Shows what the core says happened.
    pub(super) fn show_events(&mut self) {
        for event in self.core.take_events() {
            let (key, kind) = toast_for(event);
            // A take of the Creator says how many files it has.
            let files = (self.core.mode() == AppMode::Creator)
                .then(|| self.core.model())
                .map(|m| {
                    media_files(
                        m.take.game_sound,
                        m.camera.chosen(),
                        m.mic.state != MicState::Off,
                    )
                });
            match self.take_counts.words(self.core.lang(), event, files) {
                Some(words) => self.notice(&words, kind),
                None => self.toast(key, kind),
            }
        }
    }

    pub(super) fn toast(&mut self, key: i18n::Key, kind: ToastKind) {
        self.notice(i18n::tr(self.core.lang(), key), kind);
    }

    fn notice(&mut self, words: &str, kind: ToastKind) {
        let creator = self.core.mode() == AppMode::Creator;
        self.toasts.show(words, kind, creator);
        self.needs_redraw = true;
    }
}
