//! The shortcuts that really work on this machine: the ones of the window and
//! the global ones the machine registered. One that was not registered is not
//! listed.

use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::view::Model;

/// A key (or a chord) and what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub keys: String,
    pub label: String,
}

/// The list, most useful first.
pub fn shortcuts(m: &Model) -> Vec<Shortcut> {
    let word = |key| tr(m.lang, key).to_owned();
    let mut list = vec![
        Shortcut {
            keys: "Tab".into(),
            label: word(Key::StripStudio),
        },
        Shortcut {
            keys: "F".into(),
            label: word(Key::StripFullscreen),
        },
        Shortcut {
            keys: "C".into(),
            label: word(Key::StripStill),
        },
    ];
    // The viewer only plays.
    let records = m.mode != AppMode::Viewer;
    if records && !m.replay.hotkey.is_empty() {
        list.push(Shortcut {
            keys: m.replay.hotkey.clone(),
            label: word(Key::StripSaveClip),
        });
    }
    if records && !m.replay.record_hotkey.is_empty() {
        list.push(Shortcut {
            keys: m.replay.record_hotkey.clone(),
            label: word(Key::StripRecord),
        });
    }
    // Scenes are the Studio's.
    if !m.mode.is_player() {
        list.push(Shortcut {
            keys: "Ctrl+Alt+F1-F9".into(),
            label: word(Key::StripScenes),
        });
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_model::model;
    use luminifex_domain::i18n::Lang;

    #[test]
    fn the_shortcuts_are_the_machines() {
        let mut m = model();
        m.mode = AppMode::Creator;
        m.lang = Lang::Es;
        m.replay.hotkey = "Ctrl+Alt+S".into();
        m.replay.record_hotkey = "Ctrl+Alt+R".into();
        let list = shortcuts(&m);
        assert!(list
            .iter()
            .any(|s| s.keys == "Ctrl+Alt+S" && s.label == "Guardar clip"));
        assert!(list
            .iter()
            .any(|s| s.keys == "Ctrl+Alt+R" && s.label == "Grabar"));
    }

    #[test]
    fn a_hotkey_the_machine_did_not_give_is_not_listed() {
        let mut m = model();
        m.mode = AppMode::Creator;
        m.replay.hotkey.clear();
        m.replay.record_hotkey.clear();
        let list = shortcuts(&m);
        assert!(list.iter().all(|s| !s.keys.contains("Ctrl+Alt+S")));
        assert!(list.iter().any(|s| s.keys == "Tab"));
    }

    #[test]
    fn the_viewer_lists_only_what_playing_uses() {
        let mut m = model();
        m.mode = AppMode::Viewer;
        m.replay.hotkey = "Ctrl+Alt+S".into();
        assert!(shortcuts(&m).iter().all(|s| s.keys != "Ctrl+Alt+S"));
    }
}
