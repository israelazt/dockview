//! The footer of the Studio: audio, save a clip, record and go live, in rows
//! of 6 rem at 2 rem from the bottom edge.

use luminifex_domain::broadcast::StreamState;
use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::view::{Action, MicState, Model, RecState};

use super::StudioSection;
use crate::arena::type_scale::BODY;
use crate::arena::{button, clock_label, record_icon, slider, switch};
use crate::input::Pointer;
use crate::{Rect, Ui};

const ID_VOLUME: u32 = 500;
const ID_MIC: u32 = 501;
const ID_SAVE: u32 = 502;
const ID_RECORD: u32 = 503;
const ID_LIVE: u32 = 504;

/// The height of the row, in rem, and the space under it.
pub const HEIGHT: f32 = 6.0;
pub const EDGE: f32 = 2.0;

/// Below this width the four pieces do not fit in one row.
fn one_row(w: f32) -> bool {
    w >= rem(24.0 + 18.0 + 16.0 + 20.0) + 3.0 * rem(0.5)
}

/// What the footer measures in a room `w` wide: one row, or two.
pub fn height(w: f32) -> f32 {
    if one_row(w) {
        rem(HEIGHT)
    } else {
        2.0 * rem(HEIGHT) + rem(0.5)
    }
}

/// The four pieces for a room `w` wide whose footer has its top at `y`:
/// audio, save a clip, record and go live. In a narrow room, two and two.
pub fn pieces(w: f32, y: f32) -> [Rect; 4] {
    let (gap, h) = (rem(0.5), rem(HEIGHT));
    let (save, rec, live) = (rem(18.0), rem(16.0), rem(20.0));
    if !one_row(w) {
        let pair = |a: f32, b: f32, y: f32| {
            let first = (w - gap).max(0.0) * a / (a + b);
            let second = (w - gap - first).max(0.0);
            [
                Rect::new(0.0, y, first, h),
                Rect::new(first + gap, y, second, h),
            ]
        };
        let [audio, clip] = pair(rem(24.0), save, y);
        let [record, go] = pair(rec, live, y + h + gap);
        return [audio, clip, record, go];
    }
    let audio = w - save - rec - live - 3.0 * gap;
    let mut x = 0.0;
    let mut out = [Rect::new(0.0, y, 0.0, h); 4];
    for (r, wd) in out.iter_mut().zip([audio, save, rec, live]) {
        *r = Rect::new(x, y, wd, h);
        x += wd + gap;
    }
    out
}

#[derive(Debug, Default)]
pub struct Footer {
    actions: Vec<Action>,
    section: Option<StudioSection>,
    pressed: Option<u32>,
    dragging: bool,
    areas: Vec<Rect>,
}

impl Footer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// A section of the Studio the footer asked to open (going live without a
    /// key).
    pub fn take_section(&mut self) -> Option<StudioSection> {
        self.section.take()
    }

    pub fn wants_pointer(&self, pos: Option<(f32, f32)>) -> bool {
        pos.is_some_and(|(x, y)| self.areas.iter().any(|r| r.contains(x, y)))
    }

    fn clicked(&mut self, id: u32, r: Rect, p: &Pointer) -> bool {
        let inside = p.pos.is_some_and(|(x, y)| r.contains(x, y));
        if p.just_pressed && inside {
            self.pressed = Some(id);
        }
        if p.just_released && self.pressed == Some(id) {
            self.pressed = None;
            return inside;
        }
        false
    }

    /// Draws the row across the bottom of a room `size` big; the pointer is in
    /// the room's coordinates.
    pub fn frame(&mut self, ui: &mut Ui, m: &Model, p: &Pointer, size: (f32, f32)) {
        let t = &m.theme;
        let lang = m.lang;
        let y = size.1 - rem(EDGE) - height(size.0);
        let [audio, save, record, live] = pieces(size.0, y);
        let hover = |r: Rect| p.pos.is_some_and(|(x, y)| r.contains(x, y));
        self.areas.clear();
        self.areas.extend([audio, save, record, live]);

        // Audio: two rows.
        ui.rect(audio, t.panel);
        let (pad, row_h) = (rem(2.0), rem(3.0));
        let game = tr(lang, Key::ViewerGame);
        let mic = tr(lang, Key::TileMic);
        let label_w = BODY.measure(ui, game).0.max(BODY.measure(ui, mic).0);
        let row1 = audio.y + rem(0.0);
        let gy = row1 + (row_h - BODY.measure(ui, game).1) / 2.0;
        BODY.draw(ui, game, audio.x + pad, gy, t.ink);
        let percent = format!("{} %", (m.volume * 100.0).round() as i32);
        let pw = BODY.measure(ui, "100 %").0;
        let track = Rect::new(
            audio.x + pad + label_w + rem(1.0),
            row1,
            (audio.w - 2.0 * pad - label_w - pw - 2.0 * rem(1.0)).max(rem(4.0)),
            row_h,
        );
        let vs = ui.focus.slider(ID_VOLUME, track, game, hover(track), true);
        slider::draw(ui, t, AppMode::Studio, track, m.volume, vs);
        let py = row1 + (row_h - BODY.measure(ui, &percent).1) / 2.0;
        BODY.draw(ui, &percent, track.x + track.w + rem(1.0), py, t.ink);
        self.volume(m, track, p, ui);

        let row2 = audio.y + row_h;
        let my = row2 + (row_h - BODY.measure(ui, mic).1) / 2.0;
        BODY.draw(ui, mic, audio.x + pad, my, t.ink);
        let on = m.mic.state != MicState::Off;
        let sw_label = tr(
            lang,
            if on {
                Key::StudioFooterOn
            } else {
                Key::StudioFooterOff
            },
        );
        let sw = Rect::new(audio.x + pad + label_w + rem(1.0), row2, rem(8.0), row_h);
        let ss = ui.focus.state(ID_MIC, sw, mic, hover(sw), true);
        switch::draw(ui, t, AppMode::Studio, sw, sw_label, on, ss);
        if self.clicked(ID_MIC, sw, p) || ui.focus.take_press(ID_MIC) {
            self.actions.push(Action::ToggleMic);
        }

        // Save a clip.
        let title = tr(lang, Key::FooterSaveClip).to_uppercase();
        let help = (!m.replay.hotkey.is_empty()).then_some(m.replay.hotkey.as_str());
        let st = ui.focus.state(ID_SAVE, save, &title, hover(save), true);
        button::secondary(ui, t, save, &title, help, st, 0.0);
        if self.clicked(ID_SAVE, save, p) || ui.focus.take_press(ID_SAVE) {
            self.actions.push(Action::SaveReplay);
        }

        // Record.
        let recording = m.rec.state != RecState::Idle;
        let inner = Rect::new(
            record.x + rem(5.0),
            record.y,
            (record.w - rem(5.0)).max(0.0),
            record.h,
        );
        let key = m.replay.record_hotkey.as_str();
        let st = ui.focus.state(
            ID_RECORD,
            record,
            tr(lang, Key::StudioFooterRecord),
            hover(record),
            true,
        );
        if recording {
            ui.rect(record, t.rec);
            let stop = tr(lang, Key::FsStop);
            button::recording(
                ui,
                t,
                inner,
                &clock_label(m.rec.seconds),
                Some(stop),
                st,
                0.0,
            );
        } else {
            ui.rect(record, t.panel);
            let title = tr(lang, Key::StudioFooterRecord).to_uppercase();
            button::secondary(
                ui,
                t,
                inner,
                &title,
                (!key.is_empty()).then_some(key),
                st,
                0.0,
            );
        }
        record_icon::draw(
            ui,
            t,
            record.x + rem(2.0) + rem(1.5),
            record.y + record.h / 2.0,
            recording,
        );
        if self.clicked(ID_RECORD, record, p) || ui.focus.take_press(ID_RECORD) {
            self.actions.push(Action::ToggleRecord);
        }

        // Go live.
        let (title, help, going) = match m.stream.state {
            StreamState::Live | StreamState::Reconnecting | StreamState::Connecting => (
                tr(lang, Key::NavLive).to_uppercase(),
                tr(lang, Key::StudioFooterEnd),
                true,
            ),
            _ if !m.stream.has_key => (
                tr(lang, Key::StudioFooterGoLive).to_uppercase(),
                tr(lang, Key::StudioFooterSetup),
                false,
            ),
            _ => (
                tr(lang, Key::StudioFooterGoLive).to_uppercase(),
                tr(lang, Key::StudioFooterNotLive),
                false,
            ),
        };
        let st = ui.focus.state(ID_LIVE, live, &title, hover(live), true);
        if going {
            button::recording(ui, t, live, &title, Some(help), st, 0.0);
        } else {
            button::primary(ui, t, live, &title, Some(help), st, 0.0);
        }
        if self.clicked(ID_LIVE, live, p) || ui.focus.take_press(ID_LIVE) {
            if !going && !m.stream.has_key {
                self.section = Some(StudioSection::Stream);
            } else {
                self.actions.push(Action::ToggleStream);
            }
        }
    }

    fn volume(&mut self, m: &Model, track: Rect, p: &Pointer, ui: &mut Ui) {
        let inside = p.pos.is_some_and(|(x, y)| track.contains(x, y));
        if p.just_pressed && inside {
            self.dragging = true;
        }
        if !p.down {
            self.dragging = false;
        }
        let mut push = |v: f32| {
            let v = ((v * 100.0).round() / 100.0).clamp(0.0, 1.0);
            if (v - m.volume).abs() > f32::EPSILON {
                self.actions.push(Action::SetVolume(v));
            }
        };
        if self.dragging {
            if let Some((x, _)) = p.pos {
                push(slider::value_at(track, x));
            }
        } else if p.wheel != 0.0 && inside {
            push(m.volume + p.wheel * 0.05);
        }
        let steps = ui.focus.take_adjust(ID_VOLUME);
        if steps != 0 {
            push(m.volume + steps as f32 * 0.05);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_model::model;

    fn run(f: &mut Footer, m: &Model, p: &Pointer) {
        let mut ui = Ui::new();
        ui.begin((1440, 810), 1.0);
        f.frame(&mut ui, m, p, (1440.0, 746.0));
    }

    fn click(f: &mut Footer, m: &Model, at: (f32, f32)) {
        let mut p = Pointer {
            pos: Some(at),
            ..Pointer::default()
        };
        run(f, m, &p);
        p.just_pressed = true;
        p.down = true;
        run(f, m, &p);
        p.just_pressed = false;
        p.down = false;
        p.just_released = true;
        run(f, m, &p);
    }

    fn studio() -> Model {
        let mut m = model();
        m.mode = AppMode::Studio;
        m.stream.has_key = true;
        m
    }

    #[test]
    fn the_widths_are_the_guides_and_the_audio_takes_the_rest() {
        let p = pieces(1440.0, 600.0);
        assert_eq!((p[1].w, p[2].w, p[3].w), (288.0, 256.0, 320.0));
        assert_eq!(p[0].w, 1440.0 - 288.0 - 256.0 - 320.0 - 24.0);
        assert_eq!(p[3].x + p[3].w, 1440.0);
        assert_eq!(p[0].h, 96.0);
    }

    #[test]
    fn a_narrow_room_puts_them_two_and_two_inside_the_window() {
        for w in [960.0, 1100.0, 1271.0] {
            let p = pieces(w, 400.0);
            assert_eq!(height(w), 200.0);
            assert_eq!((p[0].y, p[1].y), (400.0, 400.0));
            assert_eq!((p[2].y, p[3].y), (504.0, 504.0));
            for r in [p[1], p[3]] {
                assert!((r.x + r.w - w).abs() < 0.01, "{w}: {r:?}");
            }
        }
        assert_eq!(height(1272.0), 96.0);
    }

    #[test]
    fn record_and_stream_are_independent() {
        let m = studio();
        let mut f = Footer::new();
        let p = pieces(1440.0, 746.0 - 128.0);
        click(&mut f, &m, p[2].center());
        assert_eq!(f.take_actions(), vec![Action::ToggleRecord]);
        click(&mut f, &m, p[3].center());
        assert_eq!(f.take_actions(), vec![Action::ToggleStream]);
        click(&mut f, &m, p[1].center());
        assert_eq!(f.take_actions(), vec![Action::SaveReplay]);
    }

    #[test]
    fn go_live_without_a_key_opens_streaming() {
        let mut m = studio();
        m.stream.has_key = false;
        let mut f = Footer::new();
        let p = pieces(1440.0, 746.0 - 128.0);
        click(&mut f, &m, p[3].center());
        assert!(f.take_actions().is_empty());
        assert_eq!(f.take_section(), Some(StudioSection::Stream));
    }

    #[test]
    fn the_microphone_switch_and_the_volume_ask_for_their_actions() {
        let m = studio();
        let mut f = Footer::new();
        let p = pieces(1440.0, 746.0 - 128.0);
        click(&mut f, &m, (p[0].x + 200.0, p[0].y + 72.0));
        assert_eq!(f.take_actions(), vec![Action::ToggleMic]);
    }
}
