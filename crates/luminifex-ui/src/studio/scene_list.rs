//! The scenes as rows: a dot that says which one is on air, its name, a line
//! under it with what it holds and, at the right, the key that switches to it.

use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::view::{Action, Model, SceneAction};

use luminifex_domain::design::{rem, BAR};
use luminifex_domain::navigation::AppMode;

use super::scenes::MAX_SCENES;
use super::StudioPanel;
use crate::arena::type_scale::{BODY, DATA};
use crate::arena::{list_row, State};
use crate::fit::fit_text;
use crate::{Rect, Ui};

/// Height of one scene row.
pub(super) const SCENE_ROW_H: f32 = 64.0;

/// How many rows the list shows: the plain source and each scene, up to the cap.
pub(super) fn row_count(m: &Model) -> usize {
    (1 + m.scenes.names.len()).min(MAX_SCENES + 1)
}

/// The name of row `i` (the plain source first, then each scene).
fn name(m: &Model, i: usize) -> String {
    match i.checked_sub(1) {
        None => tr(m.lang, Key::ScenePlain).to_owned(),
        Some(s) => m.scenes.names.get(s).cloned().unwrap_or_default(),
    }
}

/// The line under the name: how many layers the scene has.
pub(super) fn subtitle(m: &Model, i: usize) -> String {
    let Some(scene) = i.checked_sub(1) else {
        return tr(m.lang, Key::ScenePlainNote).to_owned();
    };
    let n = m.scenes.layer_counts.get(scene).copied().unwrap_or(0);
    let word = if n == 1 {
        Key::SceneLayerOne
    } else {
        Key::SceneLayerMany
    };
    format!("{n} {}", tr(m.lang, word))
}

/// The global hotkey of row `i`: Ctrl+Alt+F12 for the plain source and
/// Ctrl+Alt+F1 to F9 for the first nine scenes.
pub(super) fn hotkey(i: usize) -> Option<String> {
    match i {
        0 => Some("F12".to_owned()),
        1..=9 => Some(format!("F{i}")),
        _ => None,
    }
}

impl StudioPanel {
    /// Draws the rows at `(x, y)`, `w` wide. Returns their height.
    pub(super) fn scene_rows(&mut self, ui: &mut Ui, m: &Model, (x, y, w): (f32, f32, f32)) -> f32 {
        let t = &m.theme;
        let active = m.scenes.active.map_or(0, |i| i + 1);
        for i in 0..row_count(m) {
            let top = y + i as f32 * SCENE_ROW_H;
            let row = Rect::new(x, top, w, SCENE_ROW_H);
            let hit = self.item(row, Action::Scene(SceneAction::Activate(i.checked_sub(1))));
            let hover = self.hover_amount(hit) > 0.5;
            let on = i == active;
            let state = State {
                hover,
                ..State::IDLE
            };
            let inner = list_row::draw(ui, t, AppMode::Studio, row, on, state);
            let cy = top + (SCENE_ROW_H - BAR) / 2.0;
            // The key, at the right, takes its room first.
            let mut right = inner.x + inner.w;
            if let Some(key) = hotkey(i) {
                let key_w = DATA.measure(ui, &key).0;
                let key_h = DATA.measure(ui, &key).1;
                DATA.draw(ui, &key, right - key_w, cy - key_h / 2.0, t.accent_ink);
                right -= key_w + rem(0.5);
            }
            let (name_h, note_h) = (BODY.measure(ui, "Ag").1, DATA.measure(ui, "Ag").1);
            let block = name_h + note_h;
            let room = (right - inner.x).max(0.0);
            let label = fit_text(ui, &name(m, i), BODY.style, room);
            BODY.draw(ui, &label, inner.x, cy - block / 2.0, t.ink);
            let note = fit_text(ui, &subtitle(m, i), DATA.style, room);
            DATA.draw(ui, &note, inner.x, cy - block / 2.0 + name_h, t.ink_dim);
        }
        row_count(m) as f32 * SCENE_ROW_H
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_model::model;

    #[test]
    fn the_plain_source_comes_first_with_its_own_key() {
        let mut m = model();
        m.scenes.names = vec!["Juego".into()];
        m.scenes.layer_counts = vec![3];
        assert_eq!(name(&m, 0), tr(m.lang, Key::ScenePlain));
        assert_eq!(name(&m, 1), "Juego");
        assert_eq!(hotkey(0).as_deref(), Some("F12"));
        assert_eq!(hotkey(1).as_deref(), Some("F1"));
        assert_eq!(hotkey(9).as_deref(), Some("F9"));
        assert_eq!(hotkey(10), None);
    }

    #[test]
    fn the_line_under_the_name_counts_the_layers() {
        let mut m = model();
        m.scenes.names = vec!["A".into(), "B".into(), "C".into()];
        m.scenes.layer_counts = vec![1, 3];
        assert_eq!(subtitle(&m, 0), tr(m.lang, Key::ScenePlainNote));
        assert_eq!(
            subtitle(&m, 1),
            format!("1 {}", tr(m.lang, Key::SceneLayerOne))
        );
        assert_eq!(
            subtitle(&m, 2),
            format!("3 {}", tr(m.lang, Key::SceneLayerMany))
        );
        assert!(
            subtitle(&m, 3).starts_with("0 "),
            "a count that is missing is none"
        );
    }

    #[test]
    fn the_list_is_capped() {
        let mut m = model();
        m.scenes.names = (0..20).map(|i| i.to_string()).collect();
        assert_eq!(row_count(&m), MAX_SCENES + 1);
    }
}
