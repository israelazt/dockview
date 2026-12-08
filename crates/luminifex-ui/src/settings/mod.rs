//! The Settings mode: a view of its own that takes the place of the picture
//! and the Studio. It shows what `SettingsView` holds and asks for what
//! `SettingsAction` names, and nothing else. The options are on the left, in
//! rows of a label and a control; the shortcuts that work are on the right (or
//! under the options when the window is narrow).

mod shortcuts;
mod toggle;
mod voice;

use luminifex_domain::brand::version_label;
use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::settings_view::SettingsAction;
use luminifex_domain::view::{Action, Model};

use crate::arena::type_scale::{BODY, DISPLAY, ROW, SECTION};
use crate::arena::{button, segmented, State};
use crate::input::Pointer;
use crate::options::{LANGS, PRESETS, THEMES, VIDEO_MODES};
use crate::{Rect, Ui};

pub use shortcuts::{shortcuts, Shortcut};
use toggle::Toggle;

/// The widest the content gets, in rem.
const MAX_W: f32 = 80.0;
const LABEL_W: f32 = 22.0;
const CONTROL_W: f32 = 30.0;
const PANEL_W: f32 = 22.0;
const ID_BASE: u32 = 600;

/// Where the page was told to go: what a click means.
#[derive(Debug, Clone, PartialEq)]
enum Click {
    Do(Action),
    OpenLog,
}

/// Where `current` is among `all`; the first when it is not there.
fn position_of<T: PartialEq>(all: &[T], current: T) -> usize {
    all.iter().position(|v| *v == current).unwrap_or(0)
}

#[derive(Debug, Default)]
pub struct SettingsPage {
    actions: Vec<Action>,
    log: bool,
    /// What can be clicked in the frame being drawn, and in the one before.
    items: Vec<(Rect, Click)>,
    before: Vec<(Rect, Click)>,
    over_item: bool,
    /// This frame: the control column's width and whether the label sits above
    /// its control (a narrow window).
    cw: f32,
    stacked: bool,
    /// How far the page is scrolled and how far it can be.
    scroll: f32,
    max_scroll: f32,
}

impl SettingsPage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_animations(&mut self, _on: bool) {}

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Whether the log was asked for, once.
    pub fn take_log_request(&mut self) -> bool {
        std::mem::take(&mut self.log)
    }

    /// Whether the pointer is over something that answers (hand cursor).
    pub fn wants_pointer(&self) -> bool {
        self.over_item
    }

    fn press(&mut self, click: Click) {
        match click {
            Click::Do(a) => self.actions.push(a),
            Click::OpenLog => self.log = true,
        }
    }

    /// Draws the page in `area` and handles the pointer, which is in the same
    /// coordinates as `area`.
    pub fn frame(&mut self, ui: &mut Ui, m: &Model, area: Rect, pointer: &Pointer, dt: f32) {
        let _ = dt;
        let t = &m.theme;
        // The wheel scrolls a page taller than its room.
        self.scroll = (self.scroll - pointer.wheel * rem(3.0)).clamp(0.0, self.max_scroll);
        let at = pointer.pos.map(|(x, y)| (x, y + self.scroll));
        let over = at.and_then(|(x, y)| self.before.iter().position(|(r, _)| r.contains(x, y)));
        self.over_item = over.is_some();
        if let (Some(i), true) = (over, pointer.just_pressed) {
            let click = self.before[i].1.clone();
            self.press(click);
        }
        // The keyboard presses what has the focus.
        for i in 0..self.before.len() {
            if ui.focus.take_press(ID_BASE + i as u32) {
                let click = self.before[i].1.clone();
                self.press(click);
            }
        }
        self.items.clear();

        ui.rect(area, t.bg);
        ui.set_offset(0.0, -self.scroll);
        let width = (area.w - 2.0 * rem(2.0)).clamp(0.0, rem(MAX_W));
        let x = area.x + (area.w - width) / 2.0;
        let mut y = area.y + rem(2.0);
        let title = tr(m.lang, Key::NavSettings).to_uppercase();
        let th = DISPLAY.measure(ui, &title).1;
        DISPLAY.draw(ui, &title, x, y, t.ink);
        y += th + rem(2.0);

        let options_w = rem(LABEL_W + CONTROL_W);
        self.stacked = width < options_w;
        self.cw = if self.stacked { width } else { rem(CONTROL_W) };
        let side_by_side = width >= options_w + rem(4.0) + rem(PANEL_W);
        let bottom = self.options(ui, m, x, y, over);
        let (px, py, pw) = if side_by_side {
            (x + options_w + rem(4.0), y, rem(PANEL_W))
        } else {
            (
                x,
                bottom + rem(4.0),
                width.min(rem(PANEL_W)).max(width.min(options_w)),
            )
        };
        let panel_bottom = self.shortcuts_panel(ui, m, Rect::new(px, py, pw, 0.0));
        ui.set_offset(0.0, 0.0);
        self.max_scroll = (bottom.max(panel_bottom) + rem(2.0) - area.y - area.h).max(0.0);
        std::mem::swap(&mut self.items, &mut self.before);
    }

    fn register(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        name: &str,
        over: Option<usize>,
        click: Click,
    ) -> State {
        let index = self.items.len();
        self.items.push((r, click));
        let hover = over == Some(index);
        ui.focus.state(ID_BASE + index as u32, r, name, hover, true)
    }

    /// The rows of options; returns the bottom of the last one.
    fn options(&mut self, ui: &mut Ui, m: &Model, x: f32, mut y: f32, over: Option<usize>) -> f32 {
        let t = &m.theme;
        let lang = m.lang;
        let row_h = rem(3.0);
        let lh = ROW.measure(ui, "Ag").1;
        let control_x = if self.stacked { x } else { x + rem(LABEL_W) };
        // How far a row advances, and where its control is under its label.
        let drop = if self.stacked { lh + rem(0.5) } else { 0.0 };
        let cw = self.cw;
        let auto = tr(lang, Key::Auto);
        let group = |ui: &mut Ui, title: Key, y: &mut f32| {
            SECTION.draw(ui, &tr(lang, title).to_uppercase(), x, *y, t.ink);
            *y += SECTION.measure(ui, "A").1 + rem(2.0);
        };
        let label = |ui: &mut Ui, key: Key, y: f32| {
            let h = ROW.measure(ui, "Ag").1;
            let at = if drop > 0.0 { y } else { y + (row_h - h) / 2.0 };
            ROW.draw(ui, tr(lang, key), x, at, t.ink);
        };

        group(ui, Key::SettingsGroupImage, &mut y);
        label(ui, Key::ImageQuality, y);
        let labels = [
            tr(lang, Key::PresetPerformance),
            tr(lang, Key::PresetBalanced),
            tr(lang, Key::PresetHigh),
        ];
        let actions: Vec<Action> = PRESETS
            .iter()
            .map(|p| Action::Settings(SettingsAction::SetPreset(*p)))
            .collect();
        self.choices(
            ui,
            m,
            (control_x, y),
            &labels,
            position_of(&PRESETS, m.settings.preset),
            actions,
            over,
        );
        y += drop + row_h + rem(2.0);
        label(ui, Key::VideoMode, y);
        let labels = [auto, tr(lang, Key::ModeCompressed)];
        let actions: Vec<Action> = VIDEO_MODES
            .iter()
            .map(|v| Action::Settings(SettingsAction::SetVideoMode(*v)))
            .collect();
        self.choices(
            ui,
            m,
            (control_x, y),
            &labels,
            position_of(&VIDEO_MODES, m.settings.video_mode),
            actions,
            over,
        );
        y += drop + row_h + rem(4.0);

        group(ui, Key::SettingsGroupLook, &mut y);
        label(ui, Key::Theme, y);
        let labels = [auto, tr(lang, Key::Dark), tr(lang, Key::Light)];
        let actions: Vec<Action> = THEMES
            .iter()
            .map(|v| Action::Settings(SettingsAction::SetTheme(*v)))
            .collect();
        self.choices(
            ui,
            m,
            (control_x, y),
            &labels,
            position_of(&THEMES, m.settings.theme_mode),
            actions,
            over,
        );
        y += drop + row_h + rem(2.0);
        label(ui, Key::Language, y);
        let labels = [auto, tr(lang, Key::English), tr(lang, Key::Spanish)];
        let actions: Vec<Action> = LANGS
            .iter()
            .map(|v| Action::Settings(SettingsAction::SetLang(*v)))
            .collect();
        self.choices(
            ui,
            m,
            (control_x, y),
            &labels,
            position_of(&LANGS, m.settings.lang_mode),
            actions,
            over,
        );
        y += drop + row_h + rem(4.0);

        group(ui, Key::SettingsGroupApp, &mut y);
        let tray = Toggle {
            label: Key::SettingsKeepInTray,
            hint: Key::SettingsKeepInTrayHint,
            on: m.settings.keep_in_tray,
            change: SettingsAction::SetKeepInTray(!m.settings.keep_in_tray),
        };
        y = self.toggle(ui, m, (x, y), tray, over);

        label(ui, Key::AppLog, y);
        let open = tr(lang, Key::AppLogOpen);
        let bw = button::text_width(ui, open).max(rem(10.0));
        let btn = Rect::new(control_x + cw - bw, y + drop, bw, row_h);
        let st = self.register(ui, btn, tr(lang, Key::AppLog), over, Click::OpenLog);
        button::text(ui, t, btn, open, true, st);
        y += drop + row_h + rem(4.0);

        group(ui, Key::SettingsGroupReplay, &mut y);
        let ready = Toggle {
            label: Key::SettingsReadyClip,
            hint: Key::SettingsReadyClipHint,
            on: m.settings.ready_clip,
            change: SettingsAction::SetReadyClip(!m.settings.ready_clip),
        };
        y = self.toggle(ui, m, (x, y), ready, over);
        let from_replay = Toggle {
            label: Key::SettingsRecordFromReplay,
            hint: Key::SettingsRecordFromReplayHint,
            on: m.settings.record_from_replay,
            change: SettingsAction::SetRecordFromReplay(!m.settings.record_from_replay),
        };
        y = self.toggle(ui, m, (x, y), from_replay, over);
        self.voice_group(ui, m, (x, y + rem(2.0)), over)
    }

    /// Contiguous options over `rect_at`, in the control column.
    #[allow(clippy::too_many_arguments)]
    fn choices(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        (x, y): (f32, f32),
        labels: &[&str],
        chosen: usize,
        actions: Vec<Action>,
        over: Option<usize>,
    ) {
        let r = Rect::new(x, y, self.cw, segmented::height());
        let cells = segmented::cells(r, labels.len());
        let mut point = segmented::On::default();
        for (i, (cell, action)) in cells.iter().zip(actions).enumerate() {
            let st = self.register(ui, *cell, labels[i], over, Click::Do(action));
            if st.hover {
                point.hover = Some(i);
            }
            if st.focused {
                point.focus = Some(i);
            }
        }
        segmented::draw(ui, &m.theme, AppMode::Settings, r, labels, chosen, point);
    }

    /// Draws the panel and returns its bottom edge.
    fn shortcuts_panel(&mut self, ui: &mut Ui, m: &Model, at: Rect) -> f32 {
        let t = &m.theme;
        let list = shortcuts(m);
        let pad = rem(2.0);
        let title = tr(m.lang, Key::ShortcutsTitle).to_uppercase();
        let (th, bh) = (SECTION.measure(ui, &title).1, BODY.measure(ui, "Ag").1);
        let footer = version_label("D3D11");
        let h = pad * 2.0 + th + rem(2.0) + list.len() as f32 * (bh + rem(1.0)) + rem(1.0) + bh;
        let panel = Rect::new(at.x, at.y, at.w, h);
        ui.rect(panel, t.panel);
        SECTION.draw(ui, &title, panel.x + pad, panel.y + pad, t.ink);
        let mut y = panel.y + pad + th + rem(2.0);
        for s in &list {
            let keys_w = BODY.measure(ui, &s.keys).0;
            let room = (panel.w - 2.0 * pad - keys_w - rem(1.0)).max(0.0);
            let label = crate::fit::fit_text(ui, &s.label, BODY.style, room);
            BODY.draw(ui, &label, panel.x + pad, y, t.ink);
            BODY.draw(
                ui,
                &s.keys,
                panel.x + panel.w - pad - keys_w,
                y,
                t.accent_ink,
            );
            y += bh + rem(1.0);
        }
        let foot = crate::fit::fit_text(ui, &footer, BODY.style, panel.w - 2.0 * pad);
        BODY.draw(ui, &foot, panel.x + pad, y + rem(1.0), t.ink_dim);
        panel.y + panel.h
    }
}

#[cfg(test)]
mod tests;
