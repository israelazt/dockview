//! The scenes as rows, with the name, what it holds and the key that switches
//! to it; the one on air has the bar of 4 px. Under them, renaming (in the row
//! itself) and deleting (the button asks) the one in use.

use luminifex_domain::design::{rem, BAR, FIELD_BORDER};
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Color;
use luminifex_domain::view::{Action, Model, SceneAction};

use super::column::{BUTTON_ROW_H, ROW_GAP};
use super::scenes::{MAX_SCENES, NAME_TEXT};
use super::{edit, intersect, PanelHit, StudioPanel};
use crate::arena::type_scale::{BODY, DATA, ROW_STRONG};
use crate::arena::{focus_outline, list_row};
use crate::fit::fit_text;
use crate::{Rect, Ui};

/// Height of one scene row.
pub(super) const SCENE_ROW_H: f32 = 64.0;

/// How many rows the list shows: the plain source and each scene, up to the cap.
pub(super) fn row_count(m: &Model) -> usize {
    (1 + m.scenes.names.len()).min(MAX_SCENES + 1)
}

/// How tall the rows are, with the air between them.
pub(super) fn height(m: &Model) -> f32 {
    row_count(m) as f32 * (SCENE_ROW_H + ROW_GAP)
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
    /// The left column: the rows and what can be done with the one in use.
    pub(super) fn scene_column(&mut self, ui: &mut Ui, m: &Model, (x, y, w): (f32, f32, f32)) {
        let below = y + self.scene_rows(ui, m, (x, y, w));
        self.scene_actions(ui, m, (x, below + ROW_GAP, w));
    }

    /// Forgets a question or a name being typed about a scene no longer in use.
    fn keep_to_the_scene_in_use(&mut self, active: Option<usize>) {
        if self.confirm_delete != active {
            self.confirm_delete = None;
        }
        let other =
            |t: &edit::EditTarget| matches!(t, edit::EditTarget::Scene(i) if Some(*i) != active);
        if self.editing.as_ref().is_some_and(|(t, _)| other(t)) {
            self.editing = None;
        }
    }

    /// Draws the rows at `(x, y)`, `w` wide. Returns their height.
    pub(super) fn scene_rows(&mut self, ui: &mut Ui, m: &Model, (x, y, w): (f32, f32, f32)) -> f32 {
        let t = &m.theme;
        self.keep_to_the_scene_in_use(m.scenes.active);
        let active = m.scenes.active.map_or(0, |i| i + 1);
        for i in 0..row_count(m) {
            let top = y + i as f32 * (SCENE_ROW_H + ROW_GAP);
            let row = Rect::new(x, top, w, SCENE_ROW_H);
            let hit = self.item(row, Action::Scene(SceneAction::Activate(i.checked_sub(1))));
            let state = self.focusable(ui, hit, row, &name(m, i));
            let inner = list_row::draw(ui, t, AppMode::Studio, row, i == active, state);
            let cy = top + (SCENE_ROW_H - BAR) / 2.0;
            // The key, at the right, takes its room first.
            let mut right = inner.x + inner.w;
            if let Some(key) = hotkey(i) {
                let (key_w, key_h) = BODY.measure(ui, &key);
                BODY.draw(ui, &key, right - key_w, cy - key_h / 2.0, t.ink);
                right -= key_w + rem(0.5);
            }
            let room = (right - inner.x).max(0.0);
            let ink = if state.hover { t.ink_dim } else { t.ink };
            let (name_h, note_h) = (ROW_STRONG.measure(ui, "Ag").1, DATA.measure(ui, "Ag").1);
            let text_y = cy - (name_h + note_h) / 2.0;
            // The name being typed takes the place of the name.
            if !(i == active && self.name_field(ui, m, i, (inner.x, text_y, room, name_h))) {
                let label = fit_text(ui, &name(m, i), ROW_STRONG.style, room);
                ROW_STRONG.draw(ui, &label, inner.x, text_y, ink);
            }
            let note = fit_text(ui, &subtitle(m, i), DATA.style, room);
            DATA.draw(ui, &note, inner.x, text_y + name_h, t.ink_dim);
        }
        height(m)
    }

    /// The text field over the name of row `i`, if it is being typed.
    fn name_field(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        i: usize,
        (x, y, w, h): (f32, f32, f32, f32),
    ) -> bool {
        let t = &m.theme;
        let Some(scene) = i.checked_sub(1) else {
            return false;
        };
        let Some((typed, before_caret)) = self
            .editing
            .as_ref()
            .filter(|(target, _)| *target == edit::EditTarget::Scene(scene))
            .map(|(_, e)| (e.text().to_owned(), e.before_caret().to_owned()))
        else {
            return false;
        };
        let field = Rect::new(x - rem(0.5), y, w + rem(0.5), h);
        if let Some(shown) = intersect(field, self.clip) {
            self.register(PanelHit::EditField, shown);
        }
        ui.panel(field, t.panel2_studio, t.field_border, FIELD_BORDER);
        self.edit_room = w - rem(0.5);
        let line_h = ui.measure("Ag", NAME_TEXT).1;
        let top = y + (h - line_h) / 2.0;
        ui.text(&typed, x, top, NAME_TEXT, t.ink);
        let caret_x = x + ui.measure(&before_caret, NAME_TEXT).0;
        ui.rect(Rect::new(caret_x, y + 4.0, 2.0, h - 8.0), t.accent_ink);
        true
    }

    /// "Rename" and "Delete" under the list, as plain text buttons. Returns
    /// their height. With no scene in use there is nothing to do.
    pub(super) fn scene_actions(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        (x, y, w): (f32, f32, f32),
    ) -> f32 {
        let t = &m.theme;
        let Some(active) = m.scenes.active else {
            return BUTTON_ROW_H;
        };
        let name = m.scenes.names.get(active).map_or("", String::as_str);
        let left = x + rem(2.0);
        if self.confirm_delete == Some(active) {
            let ask = tr(m.lang, Key::SceneDeleteName).replace("{name}", name);
            self.delete_of = Some(active);
            let room = (w - rem(4.0)).max(0.0);
            let hit = PanelHit::ConfirmDelete;
            self.text_action(ui, m, hit, (left, y, room), &ask, t.alert_ink);
            return BUTTON_ROW_H;
        }
        let typing = self
            .editing
            .as_ref()
            .is_some_and(|(target, _)| *target == edit::EditTarget::Scene(active));
        let (hit, label) = if typing {
            (PanelHit::RenameDone, tr(m.lang, Key::SceneRenameDone))
        } else {
            self.rename_of = Some((active, name.to_owned()));
            (PanelHit::Rename, tr(m.lang, Key::SceneRename))
        };
        let room = (w - rem(4.0)) / 2.0;
        let used = self.text_action(ui, m, hit, (left, y, room), label, t.ink);
        self.ask_delete_of = Some(active);
        self.text_action(
            ui,
            m,
            PanelHit::AskDelete,
            (left + used + rem(2.0), y, room),
            tr(m.lang, Key::SceneDeleteYes),
            t.ink,
        );
        BUTTON_ROW_H
    }

    /// A button that is only its words, at most `max` wide. Returns its width.
    fn text_action(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        hit: PanelHit,
        (x, y, max): (f32, f32, f32),
        label: &str,
        color: Color,
    ) -> f32 {
        let shown = fit_text(ui, label, BODY.style, max);
        let (width, line_h) = BODY.measure(ui, &shown);
        let rect = Rect::new(x, y, width, BUTTON_ROW_H);
        if let Some(on_show) = intersect(rect, self.clip) {
            self.register(hit, on_show);
        }
        let state = self.focusable(ui, hit, rect, label);
        let ink = if state.hover { m.theme.ink_dim } else { color };
        BODY.draw(ui, &shown, x, y + (BUTTON_ROW_H - line_h) / 2.0, ink);
        if state.focused {
            focus_outline(ui, rect, m.theme.ink);
        }
        width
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
