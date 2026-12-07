//! The Scenes section: pick a scene, make or delete one, and edit the layers
//! of the one in use (show or hide, remove, add a source). The same choices
//! and actions as the scenes popover; with the room the panel has, adding a
//! source needs no view of its own: the sources are listed right there.

use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::theme::Theme;
use luminifex_domain::view::{Action, Model, SceneAction};

use super::column::BUTTON_ROW_H;
use super::scene_list;
use super::widgets::{list_height, GAP, LABEL_H, ROW_H};
use super::{StudioPanel, PAD};
use crate::arena::type_scale::ROW_STRONG;
use crate::fit::fit_text;
use crate::icons;
use crate::text::Weight;
use crate::{Rect, TextStyle, Ui};

/// Scenes listed before the rest are cut off (the plain source is one more).
pub(super) const MAX_SCENES: usize = 8;
/// Most cards, screens or windows listed to add.
const MAX_ADD: usize = 5;
const PAD_TOP: f32 = 4.0;
const PAD_BOTTOM: f32 = 14.0;

pub(super) const ROW_TEXT: TextStyle = TextStyle::new(16.0, Weight::SemiBold);
/// A scene's name, in its row and while it is typed.
pub(super) const NAME_TEXT: TextStyle = ROW_STRONG.style;

/// How tall the body is: the list, the buttons and, with a scene in use, its
/// layers and the sources that can be added.
pub fn body_height(m: &Model) -> f32 {
    let s = &m.scenes;
    let mut height = PAD_TOP + scene_list::height(m) + GAP + ROW_H;
    if s.active.is_some() {
        height += GAP + BUTTON_ROW_H; // rename and delete this scene
        height += GAP + LABEL_H + s.layers.len() as f32 * ROW_H;
        if s.can_add {
            height += GAP + add_height(m);
        }
    }
    height + PAD_BOTTOM
}

/// How tall the lists of what can be added are, caption included.
pub(super) fn add_height(m: &Model) -> f32 {
    let group = |n: usize| LABEL_H + list_height(n, MAX_ADD);
    LABEL_H
        + group(m.video_devices.len())
        + group(m.sources.monitors.len())
        + group(m.sources.windows.len())
}

impl StudioPanel {
    /// Draws the body of the Scenes section with its top-left corner at the
    /// corner of `body`.
    pub(super) fn draw_scenes(&mut self, ui: &mut Ui, m: &Model, body: Rect) {
        let t = &m.theme;
        let lang = m.lang;
        let (x, w) = (body.x + PAD, body.w - PAD * 2.0);
        let mut y = body.y + PAD_TOP;
        let s = &m.scenes;

        y += self.scene_rows(ui, m, (x, y, w));
        y += GAP;
        y += self.action_row(
            ui,
            t,
            icons::PLUS,
            tr(lang, Key::SceneNew),
            Action::Scene(SceneAction::New),
            (x, y, w),
        );
        if s.active.is_none() {
            return;
        }
        y += GAP;
        y += self.scene_actions(ui, m, (body.x, y, body.w));
        y += GAP;
        y += self.caption(ui, t, tr(lang, Key::SceneLayers), x, y);
        for i in 0..s.layers.len() {
            self.layer_row(ui, m, i, (x, y, w));
            y += ROW_H;
        }
        if s.can_add {
            y += GAP;
            self.draw_add(ui, m, (x, y, w));
        }
    }

    /// The lists of what can be added to the scene: a caption and the capture
    /// cards, the screens and the windows. Returns their height.
    pub(super) fn draw_add(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        (x, mut y, w): (f32, f32, f32),
    ) -> f32 {
        let (t, lang) = (&m.theme, m.lang);
        let top = y;
        y += self.caption(ui, t, tr(lang, Key::SceneAddSource), x, y);
        y += self.caption(ui, t, tr(lang, Key::SourceCapture), x, y);
        let add_card = |i| Action::Scene(SceneAction::AddCapture(i));
        y += self.list(
            ui,
            t,
            lang,
            &m.video_devices,
            None,
            MAX_ADD,
            &add_card,
            x,
            y,
            w,
        );
        y += self.caption(ui, t, tr(lang, Key::SourceScreen), x, y);
        let add_screen = |i| Action::Scene(SceneAction::AddMonitor(i));
        y += self.list(
            ui,
            t,
            lang,
            &m.sources.monitors,
            None,
            MAX_ADD,
            &add_screen,
            x,
            y,
            w,
        );
        y += self.caption(ui, t, tr(lang, Key::SourceApp), x, y);
        let add_window = |i| Action::Scene(SceneAction::AddWindow(i));
        y += self.list(
            ui,
            t,
            lang,
            &m.sources.windows,
            None,
            MAX_ADD,
            &add_window,
            x,
            y,
            w,
        );
        y - top
    }

    /// A row that is a button: an icon and a label. Returns its height.
    fn action_row(
        &mut self,
        ui: &mut Ui,
        t: &Theme,
        icon: char,
        label: &str,
        action: Action,
        (x, y, w): (f32, f32, f32),
    ) -> f32 {
        let row = Rect::new(x, y, w, ROW_H);
        let hit = self.item(row, action);
        let hover = self.hover_amount(hit);
        ui.rect(row, t.hover.with_alpha(t.hover.a * hover));
        ui.icon(icon, x + 18.0, y + ROW_H / 2.0, 15.0, t.text_dim);
        let line_h = ui.measure("Ag", ROW_TEXT).1;
        let text = fit_text(ui, label, ROW_TEXT, w - 38.0 - 10.0);
        ui.text(
            &text,
            x + 38.0,
            y + (ROW_H - line_h) / 2.0,
            ROW_TEXT,
            t.text,
        );
        ROW_H
    }
}
