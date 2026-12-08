//! The group of the Settings page that says how Dictifex cleans the voice:
//! four choices and a line saying whether it can be used.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key, Lang};
use luminifex_domain::settings_view::SettingsAction;
use luminifex_domain::view::{Action, Model};
use luminifex_domain::voice_clean::{CleanOptions, LoudnessTarget, Readiness, Strength, VoiceTone};

use super::{position_of, SettingsPage, CONTROL_W, LABEL_W};
use crate::arena::type_scale::{DATA, ROW, SECTION};
use crate::{Rect, Ui};

/// The words of each choice, in the order of its `ALL`.
const STRENGTHS: [Key; 4] = [
    Key::VoiceOff,
    Key::VoiceSoft,
    Key::VoiceMedium,
    Key::VoiceStrong,
];
const TONES: [Key; 3] = [Key::VoiceNatural, Key::VoiceWarm, Key::VoiceRadio];
const TARGETS: [Key; 3] = [
    Key::VoiceForOver,
    Key::VoiceForVideo,
    Key::VoiceForBroadcast,
];

/// A row of the group: its name, its words, which one is chosen and what each
/// one would leave the options as.
pub(super) struct Row {
    pub label: Key,
    pub words: &'static [Key],
    pub chosen: usize,
    pub options: Vec<CleanOptions>,
}

pub(super) fn rows(now: CleanOptions) -> [Row; 4] {
    [
        Row {
            label: Key::VoiceNoise,
            words: &STRENGTHS,
            chosen: position_of(&Strength::ALL, now.noise),
            options: Strength::ALL
                .map(|noise| CleanOptions { noise, ..now })
                .to_vec(),
        },
        Row {
            label: Key::VoiceEcho,
            words: &STRENGTHS,
            chosen: position_of(&Strength::ALL, now.echo),
            options: Strength::ALL
                .map(|echo| CleanOptions { echo, ..now })
                .to_vec(),
        },
        Row {
            label: Key::VoiceTone,
            words: &TONES,
            chosen: position_of(&VoiceTone::ALL, now.voice),
            options: VoiceTone::ALL
                .map(|voice| CleanOptions { voice, ..now })
                .to_vec(),
        },
        Row {
            label: Key::VoiceTarget,
            words: &TARGETS,
            chosen: position_of(&LoudnessTarget::ALL, now.target),
            options: LoudnessTarget::ALL
                .map(|target| CleanOptions { target, ..now })
                .to_vec(),
        },
    ]
}

/// Whether Dictifex can be used, and if not why and how to get it.
pub(super) fn state_line(lang: Lang, found: Option<Readiness>) -> String {
    match found {
        Some(Readiness::Ready(v)) => {
            tr(lang, Key::VoiceDictifexReady).replace("{v}", &v.to_string())
        }
        Some(Readiness::Old(_)) => tr(lang, Key::VoiceDictifexOld).to_owned(),
        Some(Readiness::Missing) => tr(lang, Key::VoiceDictifexMissing).to_owned(),
        None => tr(lang, Key::VoiceDictifexChecking).to_owned(),
    }
}

impl SettingsPage {
    /// Draws the group at `(x, y)` and returns the bottom of its last line.
    pub(super) fn voice_group(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        (x, mut y): (f32, f32),
        over: Option<usize>,
    ) -> f32 {
        let (t, lang) = (&m.theme, m.lang);
        let title = tr(lang, Key::VoiceSection).to_uppercase();
        SECTION.draw(ui, &title, x, y, t.ink);
        y += SECTION.measure(ui, "A").1 + rem(2.0);
        let row_h = rem(3.0);
        let lh = ROW.measure(ui, "Ag").1;
        let control_x = if self.stacked { x } else { x + rem(LABEL_W) };
        let drop = if self.stacked { lh + rem(0.5) } else { 0.0 };
        for row in rows(m.settings.clean) {
            let at = if self.stacked {
                y
            } else {
                y + (row_h - lh) / 2.0
            };
            ROW.draw(ui, tr(lang, row.label), x, at, t.ink);
            let words: Vec<&str> = row.words.iter().map(|k| tr(lang, *k)).collect();
            let actions = row
                .options
                .into_iter()
                .map(|o| Action::Settings(SettingsAction::SetCleanOptions(o)))
                .collect();
            let at = (control_x, y + drop);
            self.choices(ui, m, at, &words, row.chosen, actions, over);
            y += drop + row_h + rem(2.0);
        }
        let width = if self.stacked {
            self.cw
        } else {
            rem(LABEL_W + CONTROL_W)
        };
        let line = state_line(lang, m.settings.dictifex);
        let line = crate::fit::fit_text(ui, &line, DATA.style, width);
        let bounds = Rect::new(x, y, width, DATA.measure(ui, "Ag").1);
        DATA.draw(ui, &line, bounds.x, bounds.y, t.ink_dim);
        bounds.y + bounds.h
    }
}
