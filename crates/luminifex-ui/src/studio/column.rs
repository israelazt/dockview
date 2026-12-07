//! The two columns of the Studio: the scenes at the left and, at the right,
//! the layers, what can be added and the rest of the options. Each has a title
//! that stays and, under it, what scrolls.

use luminifex_domain::design::{rem, ICON};
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::stats::Stats;
use luminifex_domain::view::{Action, Model, SceneAction};

use super::sections::{RightView, Scope, StudioSection};
use super::{layers_card, scene_list, scenes, scroll, PanelHit, StudioPanel, SCROLL_RATE};
use crate::arena::type_scale::{BODY, ROW_STRONG, SECTION};
use crate::arena::{focus_outline, left, list_row, State};
use crate::input::Pointer;
use crate::motion::smooth;
use crate::{icons, Rect, Ui};

/// Height of the title of a column, with the air under it.
pub(super) const TITLE_H: f32 = 56.0;
/// A row that is a button: "back", "add a source".
pub(super) const BUTTON_ROW_H: f32 = 48.0;
/// A row of the list of options.
const OPTION_H: f32 = 64.0;
/// Air between two rows.
pub(super) const ROW_GAP: f32 = 8.0;

/// The ids of the keyboard focus of each column start here.
const FOCUS_SIDE: u32 = 2000;
const FOCUS_MAIN: u32 = 3000;

/// How much one press of an arrow moves a slider.
const KEY_STEP: f32 = 0.05;

/// The options of "more", each a section of what the Studio can set.
const OPTIONS: [StudioSection; 5] = [
    StudioSection::Sources,
    StudioSection::Audio,
    StudioSection::Recording,
    StudioSection::Stream,
    StudioSection::Stats,
];

/// What a section is called in the column.
fn section_title(section: StudioSection) -> Key {
    match section {
        StudioSection::Sources => Key::StudioMainSource,
        StudioSection::Stats => Key::StudioData,
        other => other.title(),
    }
}

impl StudioPanel {
    /// Shows the list of what can be added to the scene.
    pub fn show_add(&mut self) {
        self.view = RightView::Add;
        self.scroll_target = 0.0;
    }

    /// Whether a new scene was asked for since the last call.
    pub fn take_new_scene(&mut self) -> bool {
        std::mem::take(&mut self.new_scene)
    }

    /// Registers `rect` for the keyboard: returns how it looks, and does what
    /// a click on `hit` does when the keyboard presses it.
    pub(super) fn focusable(
        &mut self,
        ui: &mut Ui,
        hit: PanelHit,
        rect: Rect,
        name: &str,
    ) -> State {
        let id = self.next_focus_id();
        let state = ui
            .focus
            .state(id, rect, name, self.hovered == Some(hit), true);
        if ui.focus.take_press(id) {
            self.activate(hit);
        }
        state
    }

    /// Gives the keyboard every control registered from the `from`-th on (the
    /// body of a section draws them without knowing about the focus): enter
    /// presses it, and the arrows move a slider.
    fn focus_body(&mut self, ui: &mut Ui, m: &Model, from: usize) {
        let drawn: Vec<(PanelHit, Rect)> = self.next_hits[from..].to_vec();
        for (hit, rect) in drawn {
            let focused = match hit {
                PanelHit::Slider(i) => {
                    let id = self.next_focus_id();
                    let hover = self.hovered == Some(hit);
                    let state = ui.focus.slider(id, rect, "", hover, true);
                    let steps = ui.focus.take_adjust(id);
                    if let Some(s) = self.next_sliders.get(i).filter(|_| steps != 0) {
                        let value = (s.value + steps as f32 * KEY_STEP).clamp(0.0, 1.0);
                        self.actions.push((s.make)(value));
                    }
                    state.focused
                }
                _ => self.focusable(ui, hit, rect, "").focused,
            };
            if focused {
                focus_outline(ui, rect, m.theme.ink);
            }
        }
    }

    fn next_focus_id(&mut self) -> u32 {
        let base = if self.scope == Scope::Side {
            FOCUS_SIDE
        } else {
            FOCUS_MAIN
        };
        self.focus_seq += 1;
        base + self.focus_seq - 1
    }

    /// One frame of a column: input, then the title and what scrolls under it.
    pub(super) fn frame_column(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        stats: &Stats,
        (visible, panel): (Rect, Rect),
        pointer: &Pointer,
    ) {
        self.settle_view(m);
        let list = Rect::new(
            panel.x,
            panel.y + TITLE_H,
            panel.w,
            (panel.h - TITLE_H).max(0.0),
        );
        let content_h = self.column_height(ui, m, stats, panel.w);
        self.scroll_target = scroll::clamp_scroll(self.scroll_target, content_h, list.h);
        self.hovered = self.hit_at(pointer.pos);
        self.interact(pointer, visible, content_h, list.h);
        self.scroll = if self.animations {
            smooth(self.scroll, self.scroll_target, self.dt, SCROLL_RATE)
        } else {
            self.scroll_target
        };

        self.next_hits.clear();
        self.next_items.clear();
        self.next_sliders.clear();
        self.focus_seq = 0;
        self.layer_rows = None;
        ui.set_opacity(self.openness());
        self.clip = panel;
        self.column_title(ui, m, panel);
        ui.set_clip(Some(list));
        self.clip = list;
        let top = list.y - self.scroll;
        if self.scope == Scope::Side {
            self.scene_column(ui, m, (panel.x, top, panel.w));
        } else {
            self.right_column(ui, m, stats, (panel.x, top, panel.w));
        }
        self.draw_scroll_bar(ui, &m.theme, list, content_h);
        ui.set_clip(None);
        ui.set_opacity(1.0);
        std::mem::swap(&mut self.hits, &mut self.next_hits);
        std::mem::swap(&mut self.items, &mut self.next_items);
        std::mem::swap(&mut self.sliders, &mut self.next_sliders);
    }

    /// A list of what to add is no use once nothing fits.
    fn settle_view(&mut self, m: &Model) {
        if self.view == RightView::Add && (m.scenes.active.is_none() || !m.scenes.can_add) {
            self.view = RightView::Layers;
        }
    }

    fn column_height(&self, ui: &mut Ui, m: &Model, stats: &Stats, width: f32) -> f32 {
        if self.scope == Scope::Side {
            return scene_list::height(m) + ROW_GAP + BUTTON_ROW_H;
        }
        match self.view {
            RightView::Layers => layers_card::column_height(m),
            RightView::Add => BUTTON_ROW_H + 2.0 * ROW_GAP + scenes::add_height(m),
            RightView::More => OPTIONS.len() as f32 * (OPTION_H + ROW_GAP),
            RightView::Section(section) => {
                BUTTON_ROW_H + ROW_GAP + section.body_height(ui, m, stats, width)
            }
        }
    }

    fn column_title(&mut self, ui: &mut Ui, m: &Model, panel: Rect) {
        let t = &m.theme;
        let key = if self.scope == Scope::Side {
            Key::StudioScenes
        } else {
            match self.view {
                RightView::Layers => Key::SceneLayers,
                RightView::Add => Key::SceneAddSource,
                RightView::More => Key::StudioMore,
                RightView::Section(section) => section_title(section),
            }
        };
        let button = Rect::new(
            panel.x + panel.w - rem(1.0) - BUTTON_ROW_H,
            panel.y,
            BUTTON_ROW_H,
            BUTTON_ROW_H,
        );
        let title = Rect::new(panel.x, panel.y, button.x - panel.x + rem(1.0), button.h);
        left(ui, title, rem(2.0), tr(m.lang, key), SECTION, t.ink);
        // The button at the right of the title: a new scene, or the options.
        let (hit, glyph, name) = if self.scope == Scope::Side {
            let hit = self.item(button, Action::Scene(SceneAction::New));
            (hit, icons::PLUS, Key::SceneNew)
        } else if self.view == RightView::Layers {
            let hit = PanelHit::View(RightView::More);
            self.register(hit, button);
            (hit, icons::SLIDERS, Key::StudioMore)
        } else {
            return;
        };
        let state = self.focusable(ui, hit, button, tr(m.lang, name));
        let (cx, cy) = button.center();
        let ink = if state.hover { t.ink_dim } else { t.ink };
        ui.icon(glyph, cx, cy, ICON, ink);
        if state.focused {
            focus_outline(ui, button, t.ink);
        }
    }

    /// A button as wide as the column, with its label at the left.
    pub(super) fn column_button(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        hit: PanelHit,
        row: Rect,
        label: &str,
    ) {
        let t = &m.theme;
        if let Some(shown) = super::intersect(row, self.clip) {
            self.register(hit, shown);
        }
        let state = self.focusable(ui, hit, row, label);
        ui.rect(row, t.panel2_studio);
        let ink = if state.hover { t.ink_dim } else { t.ink };
        left(ui, row, rem(2.0), label, BODY, ink);
        if state.focused {
            focus_outline(ui, row, t.ink);
        }
    }

    fn right_column(&mut self, ui: &mut Ui, m: &Model, stats: &Stats, (x, y, w): (f32, f32, f32)) {
        match self.view {
            RightView::Layers => self.layers_column(ui, m, (x, y, w)),
            RightView::More => self.options_column(ui, m, (x, y, w)),
            RightView::Add => {
                let below = self.back_row(ui, m, (x, y, w));
                let height = scenes::add_height(m) + ROW_GAP;
                ui.rect(Rect::new(x, below, w, height), m.theme.panel);
                let from = self.next_hits.len();
                self.draw_add(ui, m, (x + rem(1.0), below + ROW_GAP, w - rem(2.0)));
                self.focus_body(ui, m, from);
            }
            RightView::Section(section) => {
                let below = self.back_row(ui, m, (x, y, w));
                let height = section.body_height(ui, m, stats, w);
                let body = Rect::new(x, below, w, height);
                ui.rect(body, m.theme.panel);
                let from = self.next_hits.len();
                self.draw_body(ui, m, stats, section, body);
                self.focus_body(ui, m, from);
            }
        }
    }

    /// "Back to the layers"; returns where what is under it starts.
    fn back_row(&mut self, ui: &mut Ui, m: &Model, (x, y, w): (f32, f32, f32)) -> f32 {
        let row = Rect::new(x, y, w, BUTTON_ROW_H);
        let hit = PanelHit::View(RightView::Layers);
        self.column_button(ui, m, hit, row, tr(m.lang, Key::StudioBackToLayers));
        y + BUTTON_ROW_H + ROW_GAP
    }

    fn options_column(&mut self, ui: &mut Ui, m: &Model, (x, y, w): (f32, f32, f32)) {
        let t = &m.theme;
        for (i, section) in OPTIONS.into_iter().enumerate() {
            let row = Rect::new(x, y + i as f32 * (OPTION_H + ROW_GAP), w, OPTION_H);
            let hit = PanelHit::View(RightView::Section(section));
            if let Some(shown) = super::intersect(row, self.clip) {
                self.register(hit, shown);
            }
            let label = tr(m.lang, section_title(section));
            let state = self.focusable(ui, hit, row, label);
            let inner = list_row::draw(ui, t, AppMode::Studio, row, false, state);
            let ink = if state.hover { t.ink_dim } else { t.ink };
            left(ui, inner, 0.0, label, ROW_STRONG, ink);
            ui.icon(
                icons::CHEVRON_RIGHT,
                row.x + row.w - rem(2.0),
                row.y + row.h / 2.0,
                ICON,
                t.ink_dim,
            );
        }
    }
}
