//! The words of the fault notice (F21): a title for the first trouble and a
//! line that names only the sources that really keep recording.

use crate::events::AppEvent;
use crate::i18n::{tr, Key, Lang};
use crate::take_trouble::{TakeTrouble, TakeTroubles};

/// What a take has: the console always, the camera and the microphone when
/// they are part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sources {
    pub camera: bool,
    pub mic: bool,
}

/// The title and the line of the notice, plus how many more troubles there
/// are besides the first; `None` when nothing is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaultWords {
    pub title: String,
    pub line: String,
    pub more: usize,
}

fn title_key(trouble: TakeTrouble) -> Key {
    match trouble {
        TakeTrouble::Game => Key::FaultGame,
        TakeTrouble::Mic => Key::FaultMic,
        TakeTrouble::Camera => Key::FaultCamera,
        TakeTrouble::GameSound => Key::FaultGameSound,
        TakeTrouble::Disk => Key::FaultDisk,
    }
}

/// «La consola y la cámara siguen grabando»: only the sources of the take that
/// are not in trouble.
fn recording_line(lang: Lang, troubles: &TakeTroubles, sources: Sources) -> String {
    let mut names = Vec::new();
    if !troubles.game {
        names.push(tr(lang, Key::FaultTheConsole).to_owned());
    }
    if sources.camera && !troubles.camera {
        names.push(tr(lang, Key::FaultTheCamera).to_owned());
    }
    if sources.mic && !troubles.mic {
        names.push(tr(lang, Key::FaultTheMic).to_owned());
    }
    let and = tr(lang, Key::FaultAnd);
    let joined = match names.as_slice() {
        [] => return tr(lang, Key::FaultNothing).to_owned(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} {and} {last}", init.join(", ")),
    };
    let key = if names.len() == 1 {
        Key::FaultKeepsOne
    } else {
        Key::FaultKeepsMany
    };
    let line = tr(lang, key).replace("{a}", &joined);
    // The first word starts the sentence.
    let mut chars = line.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// The words for what is wrong now, or `None` when nothing is.
pub fn fault_words(lang: Lang, troubles: &TakeTroubles, sources: Sources) -> Option<FaultWords> {
    let first = troubles.first()?;
    let line = if first == TakeTrouble::Disk {
        tr(lang, Key::FaultDiskLine).to_owned()
    } else {
        recording_line(lang, troubles, sources)
    };
    Some(FaultWords {
        title: tr(lang, title_key(first)).to_owned(),
        line,
        more: troubles.count() - 1,
    })
}

/// How many files the take and the clip being written have, remembered from
/// when each one started: the sources may be others by the time it is saved.
#[derive(Debug, Default)]
pub struct TakeCounts {
    take: Option<u8>,
    clip: Option<u8>,
}

fn counted(lang: Lang, one: Key, many: Key, n: u8) -> String {
    if n == 1 {
        tr(lang, one).to_owned()
    } else {
        tr(lang, many).replace("{n}", &n.to_string())
    }
}

impl TakeCounts {
    /// The words for `event` when it is about a take of several files;
    /// `None` leaves the usual notice. `now` is how many files a take started
    /// at this moment would have, and `None` where there are no takes.
    pub fn words(&mut self, lang: Lang, event: AppEvent, now: Option<u8>) -> Option<String> {
        match event {
            AppEvent::RecordingStarted => {
                self.take = now;
                let n = self.take?;
                Some(counted(
                    lang,
                    Key::NoticeRecordingOne,
                    Key::NoticeRecordingMany,
                    n,
                ))
            }
            // Only said once the files are safe.
            AppEvent::RecordingSaved => {
                let n = self.take.take()?;
                Some(counted(lang, Key::NoticeSavedOne, Key::NoticeSavedMany, n))
            }
            AppEvent::RecordingFailed | AppEvent::RecordingNoSpace => {
                self.take = None;
                None
            }
            AppEvent::ClipSaving => {
                self.clip = now;
                None
            }
            AppEvent::ClipSaved => {
                let n = self.clip.take()?;
                Some(counted(lang, Key::NoticeClipOne, Key::NoticeClipMany, n))
            }
            AppEvent::ClipFailed => {
                self.clip = None;
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_is_only_said_when_the_files_are_safe_with_the_takes_own_count() {
        let mut counts = TakeCounts::default();
        let started = counts.words(Lang::Es, AppEvent::RecordingStarted, Some(4));
        assert_eq!(started.as_deref(), Some("Grabando 4 archivos separados"));
        // The sources changed since: the take still has its four.
        let saved = counts.words(Lang::Es, AppEvent::RecordingSaved, Some(2));
        assert_eq!(saved.as_deref(), Some("Guardado en 4 archivos separados"));
        assert_eq!(
            counts.words(Lang::Es, AppEvent::RecordingSaved, Some(2)),
            None
        );
    }

    #[test]
    fn a_clip_counts_what_there_was_when_it_was_asked_for() {
        let mut counts = TakeCounts::default();
        assert_eq!(counts.words(Lang::En, AppEvent::ClipSaving, Some(1)), None);
        let saved = counts.words(Lang::En, AppEvent::ClipSaved, Some(3));
        assert_eq!(saved.as_deref(), Some("Clip saved as 1 file"));
    }

    #[test]
    fn outside_the_creator_and_after_a_failure_the_usual_notice_stays() {
        let mut counts = TakeCounts::default();
        assert_eq!(
            counts.words(Lang::En, AppEvent::RecordingStarted, None),
            None
        );
        counts.words(Lang::En, AppEvent::RecordingStarted, Some(2));
        counts.words(Lang::En, AppEvent::RecordingFailed, Some(2));
        assert_eq!(
            counts.words(Lang::En, AppEvent::RecordingSaved, Some(2)),
            None
        );
    }

    const BOTH: Sources = Sources {
        camera: true,
        mic: true,
    };

    fn only(f: impl FnOnce(&mut TakeTroubles)) -> TakeTroubles {
        let mut t = TakeTroubles::default();
        f(&mut t);
        t
    }

    #[test]
    fn nothing_wrong_says_nothing() {
        assert_eq!(fault_words(Lang::Es, &TakeTroubles::default(), BOTH), None);
    }

    #[test]
    fn the_title_agrees_with_the_source() {
        let w = |t: TakeTroubles| fault_words(Lang::Es, &t, BOTH).unwrap().title;
        assert_eq!(w(only(|t| t.game = true)), "Consola desconectada");
        assert_eq!(w(only(|t| t.camera = true)), "Cámara desconectada");
        assert_eq!(w(only(|t| t.mic = true)), "Micrófono desconectado");
        assert_eq!(w(only(|t| t.game_sound = true)), "Sonido del juego perdido");
        assert_eq!(w(only(|t| t.disk = true)), "Queda poco espacio");
    }

    #[test]
    fn the_line_names_only_what_keeps_recording() {
        let line = |t: TakeTroubles, s: Sources| fault_words(Lang::Es, &t, s).unwrap().line;
        assert_eq!(
            line(only(|t| t.mic = true), BOTH),
            "La consola y la cámara siguen grabando"
        );
        assert_eq!(
            line(
                only(|t| t.mic = true),
                Sources {
                    camera: false,
                    mic: true
                }
            ),
            "La consola sigue grabando"
        );
        assert_eq!(
            line(only(|t| t.camera = true), BOTH),
            "La consola y el micrófono siguen grabando"
        );
        assert_eq!(
            line(only(|t| t.game = true), BOTH),
            "La cámara y el micrófono siguen grabando"
        );
    }

    #[test]
    fn with_everything_lost_nothing_is_recording() {
        let all = only(|t| {
            t.game = true;
            t.camera = true;
            t.mic = true;
        });
        let w = fault_words(Lang::En, &all, BOTH).unwrap();
        assert_eq!(w.line, "Nothing is recording");
        assert_eq!(w.more, 2);
    }

    #[test]
    fn english_has_its_own_concordance() {
        let w = fault_words(Lang::En, &only(|t| t.mic = true), BOTH).unwrap();
        assert_eq!(w.title, "Microphone disconnected");
        assert_eq!(w.line, "The console and the camera keep recording");
    }

    #[test]
    fn the_disk_keeps_its_own_line() {
        let w = fault_words(Lang::Es, &only(|t| t.disk = true), BOTH).unwrap();
        assert_eq!(w.line, "Libera espacio: la grabación sigue");
    }
}
