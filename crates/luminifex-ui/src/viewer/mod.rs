//! The viewer: the picture of the game and, over it, two pieces that hide when
//! nothing moves: the main one (full screen) and the second one (volume and
//! photo). With no signal, the picture is the "no signal" screen and the
//! pieces stay.

mod layout;
pub mod no_signal;

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::view::{Action, Model, StatusKind};

use crate::arena::autohide::{Autohide, Keep};
use crate::arena::type_scale::{BODY, PRIMARY, SECTION};
use crate::arena::{button, focus_outline, slider};
use crate::input::Pointer;
use crate::{Rect, Ui};

const MAIN_ID: u32 = 200;
const VOLUME_ID: u32 = 201;
const STILL_ID: u32 = 202;
const CAPTURE_ID: u32 = 203;
/// Pixels the main piece advances on hover.
const ADVANCE: f32 = 6.0;

/// Whether the viewer has a picture to show.
pub fn has_signal(m: &Model) -> bool {
    m.status == StatusKind::Live
}

/// What to say instead of doing `action` when there is no picture: the full
/// screen and the photo need one.
pub fn no_signal_notice(m: &Model, action: &Action) -> Option<Key> {
    if m.mode != AppMode::Viewer || has_signal(m) {
        return None;
    }
    match action {
        Action::ToggleFullscreen => Some(Key::ToastNoPictureYet),
        Action::TakeStill => Some(Key::ToastNoPictureToSave),
        _ => None,
    }
}

/// The name of the card, only when it is really there.
pub fn connected_name(m: &Model) -> Option<&str> {
    if matches!(m.status, StatusKind::Problem | StatusKind::Idle) {
        return None;
    }
    m.video_selected
        .and_then(|i| m.video_devices.get(i))
        .map(String::as_str)
}

#[derive(Debug, Default)]
pub struct Viewer {
    /// The pieces never hide (the preview and the screenshots).
    always: bool,
    /// The pointer rests on the header, which hides with the pieces.
    on_header: bool,
    actions: Vec<Action>,
    hide: Autohide,
    dragging: bool,
    last_pos: Option<(f32, f32)>,
    pressed: Option<u32>,
    areas: Vec<(u32, Rect)>,
}

impl Viewer {
    pub fn new() -> Self {
        Self::default()
    }

    /// With `always`, the pieces never hide.
    pub fn with_always(always: bool) -> Self {
        Self {
            always,
            ..Self::default()
        }
    }

    /// Says whether the pointer is on the header. The content does not get
    /// the pointer there, so without this the header would leave from under it.
    pub fn set_on_header(&mut self, on_header: bool) {
        self.on_header = on_header;
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Whether the pointer is over something that answers.
    pub fn wants_pointer(&self, pos: Option<(f32, f32)>) -> bool {
        self.hide.takes_input()
            && pos.is_some_and(|(x, y)| self.areas.iter().any(|(_, r)| r.contains(x, y)))
    }

    /// Whether it is still moving or on screen (the window keeps drawing).
    pub fn is_visible(&self) -> bool {
        self.hide.is_visible()
    }

    /// Whether the cursor is hidden along with the pieces.
    pub fn is_hidden(&self) -> bool {
        !self.hide.is_visible()
    }

    /// How far a header `height` high, across a window of `size`, is off the
    /// screen: it hides with the pieces, towards the top.
    pub fn header_offset(&self, height: f32, size: (f32, f32)) -> (f32, f32) {
        self.hide.offset(Rect::new(0.0, 0.0, size.0, height), size)
    }

    /// Draws the viewer's pieces (and, with no signal, its screen).
    pub fn frame(&mut self, ui: &mut Ui, m: &Model, pointer: &Pointer, dt: f32, animations: bool) {
        let t = &m.theme;
        let (w, h) = ui.logical_size();
        if !has_signal(m) {
            let title = tr(m.lang, Key::NoSignal).to_uppercase();
            let connected =
                connected_name(m).map(|n| tr(m.lang, Key::DeviceConnected).replace("{name}", n));
            let words = no_signal::Words {
                title: &title,
                hint: tr(m.lang, Key::NoSignalHint),
                connected: connected.as_deref(),
            };
            no_signal::draw(ui, t, Rect::new(0.0, 0.0, w, h), &words);
        }
        let moved = pointer.pos != self.last_pos || pointer.just_pressed || pointer.wheel != 0.0;
        self.last_pos = pointer.pos;
        let keep = Keep {
            dragging: self.dragging,
            focus_inside: ui.focus.is_active(),
            always: self.always || self.on_header || !has_signal(m),
        };
        self.hide.update(dt, moved, keep, animations);
        let input = self.hide.takes_input();

        let lang = m.lang;
        let still = format!("{} [C]", tr(lang, Key::StripStill));
        let capture = m.snip.then(|| tr(lang, Key::BarCapture));
        let game = tr(lang, Key::ViewerGame);
        let percent = format!("{} %", (m.volume * 100.0).round() as i32);
        let gap = rem(2.0);
        let slider_w = rem(10.0);
        let mut side_w = 2.0 * gap + BODY.measure(ui, game).0 + gap + slider_w + gap;
        side_w += BODY.measure(ui, "100 %").0 + gap + button::text_width(ui, &still);
        if let Some(c) = capture {
            side_w += gap + button::text_width(ui, c);
        }
        let (main, side) = layout::pieces((w, h), side_w);
        let away = self.hide.offset(main.union(side), (w, h));
        ui.set_offset(away.0, away.1);

        let pos = pointer.pos.filter(|_| input);
        let over = |r: Rect| pos.is_some_and(|(x, y)| r.contains(x, y));
        self.areas.clear();
        self.areas.push((MAIN_ID, main));
        self.areas.push((100, side));

        // The main piece.
        let hover = over(main);
        let st = ui
            .focus
            .state(MAIN_ID, main, tr(lang, Key::Fullscreen), hover, input);
        let shown = if hover || st.focused {
            Rect::new(main.x + ADVANCE, main.y, main.w, main.h)
        } else {
            main
        };
        ui.rect(shown, t.accent);
        let pad = rem(2.0);
        let label = tr(lang, Key::Fullscreen).to_uppercase();
        let lh = PRIMARY.measure(ui, &label).1;
        PRIMARY.draw(
            ui,
            &label,
            shown.x + pad,
            shown.y + (shown.h - lh) / 2.0,
            t.on_accent,
        );
        let key_w = SECTION.measure(ui, "[F]").0;
        let kh = SECTION.measure(ui, "[F]").1;
        SECTION.draw(
            ui,
            "[F]",
            shown.x + shown.w - pad - key_w,
            shown.y + (shown.h - kh) / 2.0,
            t.on_accent,
        );
        if st.focused {
            focus_outline(ui, shown, t.on_accent);
        }

        // The second piece.
        ui.rect(side, t.panel_viewer);
        let mut x = side.x + gap;
        let ty = |s: &str, ui: &mut Ui| side.y + (side.h - BODY.measure(ui, s).1) / 2.0;
        let gy = ty(game, ui);
        BODY.draw(ui, game, x, gy, t.ink);
        x += BODY.measure(ui, game).0 + gap;
        let track = Rect::new(
            x,
            side.y + (side.h - slider::height()) / 2.0,
            slider_w,
            slider::height(),
        );
        let vs = ui
            .focus
            .slider(VOLUME_ID, track, tr(lang, Key::Volume), over(track), input);
        slider::draw(ui, t, AppMode::Viewer, track, m.volume, vs);
        self.areas.push((VOLUME_ID, track));
        x += slider_w + gap;
        let pw = BODY.measure(ui, "100 %").0;
        let py = ty(&percent, ui);
        BODY.draw(ui, &percent, x, py, t.ink);
        x += pw + gap;
        let mut buttons = vec![(STILL_ID, still.as_str(), Action::TakeStill)];
        if let Some(c) = capture {
            buttons.push((CAPTURE_ID, c, Action::Capture));
        }
        for (id, label, action) in buttons {
            let r = Rect::new(
                x,
                side.y + (side.h - rem(3.0)) / 2.0,
                button::text_width(ui, label),
                rem(3.0),
            );
            let st = ui.focus.state(id, r, label, over(r), input);
            button::text(ui, t, r, label, false, st);
            self.areas.push((id, r));
            if ui.focus.take_press(id) {
                self.actions.push(action.clone());
            }
            x += r.w + gap;
            self.pointer_press(id, r, pos, pointer, action);
        }
        ui.set_offset(0.0, 0.0);

        // The volume: press and drag, wheel, keyboard.
        if input {
            self.volume(m, track, pos, pointer, ui);
            if ui.focus.take_press(MAIN_ID) {
                self.actions.push(Action::ToggleFullscreen);
            }
            self.pointer_press(MAIN_ID, main, pos, pointer, Action::ToggleFullscreen);
        }
    }

    fn pointer_press(
        &mut self,
        id: u32,
        r: Rect,
        pos: Option<(f32, f32)>,
        p: &Pointer,
        action: Action,
    ) {
        let inside = pos.is_some_and(|(x, y)| r.contains(x, y));
        if p.just_pressed && inside {
            self.pressed = Some(id);
        }
        if p.just_released {
            if self.pressed == Some(id) && inside {
                self.actions.push(action);
            }
            if self.pressed == Some(id) {
                self.pressed = None;
            }
        }
    }

    fn volume(
        &mut self,
        m: &Model,
        track: Rect,
        pos: Option<(f32, f32)>,
        p: &Pointer,
        ui: &mut Ui,
    ) {
        let inside = pos.is_some_and(|(x, y)| track.contains(x, y));
        if p.just_pressed && inside {
            self.dragging = true;
        }
        if !p.down {
            self.dragging = false;
        }
        let set = |v: f32, me: &mut Self| {
            let v = (v * 100.0).round() / 100.0;
            if (v - m.volume).abs() > f32::EPSILON {
                me.actions.push(Action::SetVolume(v.clamp(0.0, 1.0)));
            }
        };
        if self.dragging {
            if let Some((x, _)) = p.pos {
                set(slider::value_at(track, x), self);
            }
        } else if p.wheel != 0.0 && pos.is_some() {
            set(m.volume + p.wheel * 0.05, self);
        }
        let steps = ui.focus.take_adjust(VOLUME_ID);
        if steps != 0 {
            set(m.volume + steps as f32 * 0.05, self);
        }
    }
}

#[cfg(test)]
mod tests;
