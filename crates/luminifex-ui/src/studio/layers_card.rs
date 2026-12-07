//! The layers of the scene in use, in the right column: one row per layer with
//! its name, the kind of source, its eye and its lock. While the layers are
//! moved each row also has its grip and the buttons that raise, lower or remove
//! it. Under them, the button that adds a source.

use luminifex_domain::design::{rem, ICON};
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Color;
use luminifex_domain::view::{Action, CurrentSource, LayerKind, Model, SceneAction};

use super::column::{BUTTON_ROW_H, ROW_GAP};
use super::sections::{RightView, StudioSection};
use super::{intersect, PanelHit, StudioPanel};
use crate::arena::type_scale::{BODY_ACTIVE, DATA};
use crate::arena::{focus_outline, list_row};
use crate::fit::fit_text;
use crate::icons;
use crate::{Rect, Ui};

/// Height of one layer row.
pub(super) const LAYER_ROW_H: f32 = 80.0;
/// And while the layers are moved, with its buttons under the name.
const MOVING_ROW_H: f32 = 128.0;

fn row_height(m: &Model) -> f32 {
    if m.scenes.editing {
        MOVING_ROW_H
    } else {
        LAYER_ROW_H
    }
}

/// The layer a drag lands on: `rows` of them are listed top layer first and
/// the pointer is `at` rows below the top of the list; the base (0) never moves
/// and nothing goes under it. A drag that cannot land anywhere keeps the layer
/// where it is.
pub(super) fn reorder_target(at: f32, rows: usize, layer: usize) -> usize {
    if rows < 3 || layer == 0 || layer >= rows {
        return layer;
    }
    let shown = (at.floor().max(0.0) as usize).min(rows - 1);
    (rows - 1 - shown).clamp(1, rows - 1)
}

/// The steps that take `layer` to `target`, one position at a time (each step
/// names where the layer is by then).
pub(super) fn reorder_actions(layer: usize, target: usize) -> Vec<Action> {
    let dir: i32 = if target > layer { 1 } else { -1 };
    (0..layer.abs_diff(target))
        .map(|k| {
            let at = (layer as i64 + i64::from(dir) * k as i64) as usize;
            Action::Scene(SceneAction::MoveLayer(at, dir))
        })
        .collect()
}

/// How tall the column is: the rows and the button that adds a source.
pub(super) fn column_height(m: &Model) -> f32 {
    if m.scenes.active.is_none() {
        return LAYER_ROW_H + ROW_GAP;
    }
    let mut height = m.scenes.layers.len() as f32 * (row_height(m) + ROW_GAP);
    if m.scenes.can_add {
        height += BUTTON_ROW_H + ROW_GAP;
    }
    height
}

fn kind_label(kind: LayerKind) -> Key {
    match kind {
        LayerKind::Capture => Key::SourceCapture,
        LayerKind::Monitor => Key::SourceScreen,
        LayerKind::Window => Key::SourceApp,
    }
}

/// What the buttons of a layer can do: move up, move down, remove. The base
/// (the first) never moves; the last one cannot go higher and the one over the
/// base cannot go lower.
pub(super) fn button_options(layer: usize, layers: usize) -> (bool, bool, bool) {
    match layer {
        i if i >= layers => (false, false, false),
        // The main picture stays at the bottom, but it can be removed.
        0 => (false, false, true),
        i => (i + 1 < layers, i > 1, true),
    }
}

/// A name and what it is under it, centred in the height of `r`.
fn two_lines(ui: &mut Ui, r: Rect, name: &str, note: &str, ink: Color, note_ink: Color) {
    let (name_h, note_h) = (BODY_ACTIVE.measure(ui, "Ag").1, DATA.measure(ui, "Ag").1);
    let top = r.y + (r.h - name_h - note_h) / 2.0;
    let name = fit_text(ui, name, BODY_ACTIVE.style, r.w);
    BODY_ACTIVE.draw(ui, &name, r.x, top, ink);
    let note = fit_text(ui, note, DATA.style, r.w);
    DATA.draw(ui, &note, r.x, top + name_h, note_ink);
}

impl StudioPanel {
    /// Draws the rows from `(x, y)`, `w` wide, and the button under them.
    pub(super) fn layers_column(&mut self, ui: &mut Ui, m: &Model, (x, y, w): (f32, f32, f32)) {
        let s = &m.scenes;
        if s.active.is_none() {
            self.main_source_row(ui, m, Rect::new(x, y, w, LAYER_ROW_H));
            return;
        }
        let (count, height) = (s.layers.len(), row_height(m));
        let pitch = height + ROW_GAP;
        self.layer_rows = Some((y, count));
        self.layer_pitch = pitch;
        let mut top = y;
        // The top layer is listed first and the base last, so "up" is up.
        for i in (0..count).rev() {
            self.layer_item(ui, m, i, Rect::new(x, top, w, height));
            top += pitch;
        }
        // Where the layer being dragged would land.
        if let Some((held, target)) = self.reorder.filter(|(h, tg)| h != tg) {
            let shown = count - 1 - target;
            let edge = if target > held { 0.0 } else { height };
            let line = Rect::new(x, y + shown as f32 * pitch + edge - 2.0, w, 4.0);
            ui.rect(line, m.theme.accent_ink);
        }
        if s.can_add {
            let row = Rect::new(x, top, w, BUTTON_ROW_H);
            let label = format!("+ {}", tr(m.lang, Key::SceneAddSource));
            self.column_button(ui, m, PanelHit::View(RightView::Add), row, &label);
        }
    }

    /// With no scene, the one source there is; it leads to choosing another.
    fn main_source_row(&mut self, ui: &mut Ui, m: &Model, row: Rect) {
        let t = &m.theme;
        let hit = PanelHit::View(RightView::Section(StudioSection::Sources));
        if let Some(shown) = intersect(row, self.clip) {
            self.register(hit, shown);
        }
        let name = m.source_name();
        let state = self.focusable(ui, hit, row, &name);
        let inner = list_row::draw(ui, t, AppMode::Studio, row, false, state);
        let kind = match m.sources.current {
            CurrentSource::Capture => Key::SourceCapture,
            CurrentSource::Monitor(_) => Key::SourceScreen,
            CurrentSource::Window(_) => Key::SourceApp,
        };
        let ink = if state.hover { t.ink_dim } else { t.ink };
        two_lines(ui, inner, &name, tr(m.lang, kind), ink, t.ink_dim);
    }

    fn layer_item(&mut self, ui: &mut Ui, m: &Model, i: usize, row: Rect) {
        let t = &m.theme;
        let layer = &m.scenes.layers[i];
        let pick = self.item(row, Action::Scene(SceneAction::SelectLayer(Some(i))));
        let state = self.focusable(ui, pick, row, &layer.name);
        let chosen = m.scenes.selected == Some(i);
        list_row::draw(ui, t, AppMode::Studio, row, chosen, state);

        let side = BUTTON_ROW_H;
        let top = row.y + (LAYER_ROW_H - side) / 2.0;
        // The eye and the lock, at the right of the name.
        let lock = Rect::new(row.x + row.w - rem(0.5) - side, top, side, side);
        let eye = Rect::new(lock.x - side, top, side, side);
        let (glyph, tone) = if layer.visible {
            (icons::EYE, t.ink)
        } else {
            (icons::EYE_OFF, t.ink_dim)
        };
        let action = Action::Scene(SceneAction::ToggleLayer(i));
        self.layer_button(ui, m, eye, (glyph, tone), &layer.name, Some(action));
        let (glyph, tone) = if layer.locked {
            (icons::LOCK, t.accent_ink)
        } else {
            (icons::LOCK_OPEN, t.ink_dim)
        };
        let action = Action::Scene(SceneAction::ToggleLock(i));
        self.layer_button(ui, m, lock, (glyph, tone), &layer.name, Some(action));

        let mut note = tr(m.lang, kind_label(layer.kind)).to_owned();
        if i == 0 {
            note = format!("{note} · {}", tr(m.lang, Key::SceneBaseTag));
        }
        let text = Rect::new(
            row.x + rem(1.0),
            row.y,
            (eye.x - row.x - rem(1.0)).max(0.0),
            LAYER_ROW_H,
        );
        let ink = if layer.visible { t.ink } else { t.ink_dim };
        two_lines(ui, text, &layer.name, &note, ink, t.ink_dim);
        if m.scenes.editing {
            let buttons = Rect::new(row.x, row.y + LAYER_ROW_H - rem(0.5), row.w, side);
            self.move_buttons(ui, m, i, buttons);
        }
    }

    /// The grip and the buttons that raise, lower or remove layer `i`.
    fn move_buttons(&mut self, ui: &mut Ui, m: &Model, i: usize, row: Rect) {
        let t = &m.theme;
        let side = BUTTON_ROW_H;
        if i > 0 {
            // The grip: held and dragged, it moves the layer in the order.
            let grip = Rect::new(row.x + rem(0.5), row.y, side, side);
            if let Some(shown) = intersect(grip, self.clip) {
                self.register(PanelHit::Grip(i), shown);
            }
            let lit = self.reorder.is_some_and(|(held, _)| held == i)
                || self.hovered == Some(PanelHit::Grip(i));
            let (gx, gy) = grip.center();
            ui.icon(
                icons::GRIP,
                gx,
                gy,
                ICON,
                if lit { t.ink } else { t.ink_dim },
            );
        }
        let (up, down, remove) = button_options(i, m.scenes.layers.len());
        let buttons = [
            (icons::CHEVRON_UP, up, SceneAction::MoveLayer(i, 1)),
            (icons::CHEVRON_DOWN, down, SceneAction::MoveLayer(i, -1)),
            (icons::CLOSE, remove, SceneAction::RemoveLayer(i)),
        ];
        let name = &m.scenes.layers[i].name;
        let mut x = row.x + row.w - rem(0.5) - 3.0 * side;
        for (glyph, enabled, action) in buttons {
            let rect = Rect::new(x, row.y, side, side);
            let (tone, action) = if enabled {
                (t.ink, Some(Action::Scene(action)))
            } else {
                (t.ink_dim.with_alpha(0.35), None)
            };
            self.layer_button(ui, m, rect, (glyph, tone), name, action);
            x += side;
        }
    }

    /// An icon button of a layer; without an action it is only drawn.
    fn layer_button(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        rect: Rect,
        (glyph, tone): (char, Color),
        name: &str,
        action: Option<Action>,
    ) {
        let (cx, cy) = rect.center();
        let Some(action) = action else {
            ui.icon(glyph, cx, cy, ICON, tone);
            return;
        };
        let hit = self.item(rect, action);
        let state = self.focusable(ui, hit, rect, name);
        if state.hover {
            ui.rect(rect, m.theme.ink.with_alpha(0.1));
        }
        ui.icon(glyph, cx, cy, ICON, tone);
        if state.focused {
            focus_outline(ui, rect, m.theme.ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_that_is_not_there_does_nothing() {
        assert_eq!(button_options(7, 3), (false, false, false));
    }

    #[test]
    fn the_base_stays_where_it_is_but_can_be_removed() {
        assert_eq!(button_options(0, 3), (false, false, true));
    }

    #[test]
    fn the_layer_over_the_base_can_only_go_up_and_the_top_one_only_down() {
        assert_eq!(button_options(1, 3), (true, false, true));
        assert_eq!(button_options(2, 3), (false, true, true));
        assert_eq!(button_options(1, 2), (false, false, true));
    }

    #[test]
    fn every_kind_has_its_own_words() {
        let kinds = [LayerKind::Capture, LayerKind::Monitor, LayerKind::Window];
        for (i, a) in kinds.iter().enumerate() {
            for b in &kinds[i + 1..] {
                assert_ne!(kind_label(*a), kind_label(*b));
            }
        }
    }
}
