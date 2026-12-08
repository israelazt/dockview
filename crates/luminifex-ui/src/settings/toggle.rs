//! A row of the Settings page that is on or off, with a line under it saying
//! what it does.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::settings_view::SettingsAction;
use luminifex_domain::view::{Action, Model};

use super::{Click, SettingsPage, CONTROL_W, LABEL_W};
use crate::arena::switch;
use crate::arena::type_scale::{DATA, ROW};
use crate::{Rect, Ui};

pub(super) struct Toggle {
    pub label: Key,
    pub hint: Key,
    pub on: bool,
    /// What pressing it asks for.
    pub change: SettingsAction,
}

impl SettingsPage {
    /// Draws the row at `(x, y)` and returns where the next one begins.
    pub(super) fn toggle(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        (x, y): (f32, f32),
        row: Toggle,
        over: Option<usize>,
    ) -> f32 {
        let (t, lang) = (&m.theme, m.lang);
        let row_h = rem(3.0);
        let lh = ROW.measure(ui, "Ag").1;
        // In a narrow window the label sits above the switch.
        let control_x = if self.stacked { x } else { x + rem(LABEL_W) };
        let drop = if self.stacked { lh + rem(0.5) } else { 0.0 };
        let at = if self.stacked {
            y
        } else {
            y + (row_h - lh) / 2.0
        };
        ROW.draw(ui, tr(lang, row.label), x, at, t.ink);
        let sw = Rect::new(control_x + self.cw - rem(7.0), y + drop, rem(7.0), row_h);
        let click = Click::Do(Action::Settings(row.change));
        let st = self.register(ui, sw, tr(lang, row.label), over, click);
        let word = if row.on {
            Key::SettingsYes
        } else {
            Key::SettingsNo
        };
        switch::draw(ui, t, AppMode::Settings, sw, tr(lang, word), row.on, st);
        let hint_y = y + drop + row_h + rem(0.5);
        let width = rem(LABEL_W + CONTROL_W);
        let hint = crate::fit::fit_text(ui, tr(lang, row.hint), DATA.style, width);
        DATA.draw(ui, &hint, x, hint_y, t.ink_dim);
        hint_y + DATA.measure(ui, "A").1 + rem(2.0)
    }
}
