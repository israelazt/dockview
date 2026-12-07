//! The three tiles and the lists that replace their pictures.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::{Color, Theme};
use luminifex_domain::view::{Action, CurrentSource, MicState, Model, RecState};

use super::layout::{fit, Layout, Tile};
use super::{Creator, Which};
use crate::arena::type_scale::{BODY, BODY_ACTIVE, DATA, ROW_STRONG, SECTION};
use crate::arena::{button, centered, focus_outline, list_row};
use crate::input::Pointer;
use crate::source_picker::{rows, Pick, Row};
use crate::{Rect, Ui};

const ID_BUTTON: u32 = 300;
const ID_ORIGIN: u32 = 310;
const ID_BACK: u32 = 320;
const ID_ROW: u32 = 400;

fn mic_name(m: &Model) -> String {
    m.mic_selected
        .and_then(|i| m.mic_devices.get(i))
        .cloned()
        .unwrap_or_default()
}

fn camera_name(m: &Model) -> String {
    m.camera
        .device
        .and_then(|i| m.video_devices.get(i))
        .cloned()
        .unwrap_or_else(|| tr(m.lang, Key::SourceNoCamera).to_owned())
}

fn recording(m: &Model) -> bool {
    m.rec.state != RecState::Idle
}

fn piece(ui: &mut Ui, r: Rect, color: Color) {
    ui.rect(r, color);
}

const ID_FULLSCREEN: u32 = 340;

pub(super) fn draw_all(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, l: &Layout) {
    background(ui, &m.theme, l.console.view);
    for (which, tile) in [
        (Which::Console, l.console),
        (Which::Camera, l.camera),
        (Which::Mic, l.mic),
    ] {
        c.areas.push(tile.info);
        draw_tile(c, ui, m, p, which, tile);
    }
    if c.picking != Some(Which::Console) {
        full_screen_button(c, ui, m, p, l.console.view);
    }
}

/// The background everywhere but where the game goes: the renderer clears to
/// black under the interface.
fn background(ui: &mut Ui, t: &Theme, console: Rect) {
    let (w, h) = ui.logical_size();
    for r in crate::around(Rect::new(0.0, 0.0, w, h), console) {
        ui.rect(r, t.bg);
    }
}

/// "Full screen [F]" over the game, in its top right corner.
fn full_screen_button(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, view: Rect) {
    let label = format!("{} [F]", tr(m.lang, Key::StripFullscreen));
    let width = button::text_width(ui, &label).min(view.w);
    let height = rem(3.0).min(view.h);
    let r = Rect::new(view.x + view.w - width, view.y, width, height);
    let st = ui
        .focus
        .state(ID_FULLSCREEN, r, &label, hovered(p, r), true);
    button::text(ui, &m.theme, r, &label, true, st);
    c.areas.push(r);
    if c.clicked(ID_FULLSCREEN, r, p) || ui.focus.take_press(ID_FULLSCREEN) {
        c.actions.push(Action::ToggleFullscreen);
    }
}

fn draw_tile(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, which: Which, tile: Tile) {
    let t = &m.theme;
    let lang = m.lang;
    let (title, origin) = match which {
        Which::Console => (tr(lang, Key::TileConsole), console_origin(m)),
        Which::Camera => (tr(lang, Key::TileCamera), camera_origin(m)),
        Which::Mic => (tr(lang, Key::TileMic), mic_origin(m)),
    };
    let id = |base: u32| base + which as u32;

    // The view: the picture, the bars or the list.
    if c.picking == Some(which) {
        device_list(c, ui, m, p, which, tile.view);
    } else {
        match which {
            Which::Console => {
                c.views.console = Some(tile.view);
            }
            Which::Camera => camera_view(c, ui, m, tile.view),
            Which::Mic => mic_bars(c, ui, m, tile.view),
        }
    }

    // The info bar.
    piece(ui, tile.info, t.panel);
    let pad = rem(2.0);
    let button_w = rem(10.0);
    let button_h = rem(3.0).min(tile.info.h);
    let btn = Rect::new(
        tile.info.x + tile.info.w - button_w,
        tile.info.y + (tile.info.h - button_h) / 2.0,
        button_w,
        button_h,
    );
    let text_w = (tile.info.w - 2.0 * pad - button_w).max(rem(4.0));
    // A short window leaves a short bar: the title and the origin get smaller.
    let big = SECTION.measure(ui, title).1 + BODY.measure(ui, "Ag").1;
    let (title_type, origin_type) = if tile.info.h >= big + rem(1.0) {
        (SECTION, BODY)
    } else {
        (BODY_ACTIVE, DATA)
    };
    let th = title_type.measure(ui, title).1;
    let oh = origin_type.measure(ui, "Ag").1;
    let top = tile.info.y + ((tile.info.h - th - oh) / 2.0).max(0.0);
    title_type.draw(ui, title, tile.info.x + pad, top, t.ink);
    let origin_fit = crate::fit::fit_text(ui, &origin, origin_type.style, text_w);
    let origin_r = Rect::new(tile.info.x + pad, top + th, text_w, oh);
    origin_type.draw(ui, &origin_fit, origin_r.x, origin_r.y, t.ink_dim);
    c.areas.push(origin_r);
    let st = ui
        .focus
        .state(id(ID_ORIGIN), origin_r, &origin, hovered(p, origin_r), true);
    if st.focused {
        focus_outline(ui, origin_r, t.ink);
    }
    if c.clicked(id(ID_ORIGIN), origin_r, p) || ui.focus.take_press(id(ID_ORIGIN)) {
        pick_device(c, m, which);
    }

    // The recording button of the tile.
    let (label, fill, ink) = tile_button(m, which);
    ui.rect(btn, fill(t));
    centered(ui, btn, label, BODY, ink(t), btn.w - rem(1.0));
    let st = ui
        .focus
        .state(id(ID_BUTTON), btn, label, hovered(p, btn), true);
    if st.focused {
        focus_outline(ui, btn, ink(t));
    }
    c.areas.push(btn);
    if c.clicked(id(ID_BUTTON), btn, p) || ui.focus.take_press(id(ID_BUTTON)) {
        tile_press(c, m, which);
    }
}

fn hovered(p: &Pointer, r: Rect) -> bool {
    p.pos.is_some_and(|(x, y)| r.contains(x, y))
}

fn console_origin(m: &Model) -> String {
    let name = m.source_name();
    let key = if m.sources.current == CurrentSource::Capture {
        Key::OriginGameBoth
    } else {
        Key::OriginVideoOnly
    };
    tr(m.lang, key).replace("{d}", &name)
}

fn camera_origin(m: &Model) -> String {
    if m.camera.chosen() {
        tr(m.lang, Key::OriginVideoOnly).replace("{d}", &camera_name(m))
    } else {
        tr(m.lang, Key::SourceNoCamera).to_owned()
    }
}

fn mic_origin(m: &Model) -> String {
    tr(m.lang, Key::OriginVoice).replace("{d}", &mic_name(m))
}

type Paint = fn(&Theme) -> Color;

fn tile_button(m: &Model, which: Which) -> (&'static str, Paint, Paint) {
    let lang = m.lang;
    let on = match which {
        Which::Console => true,
        Which::Camera => m.camera.chosen(),
        Which::Mic => m.mic.state != MicState::Off,
    };
    if recording(m) && on {
        return (tr(lang, Key::TileRecordingNow), |t| t.rec, |t| t.on_rec);
    }
    match (which, on) {
        (Which::Console, _) => (
            tr(lang, Key::TileAlwaysRecorded),
            |t| t.accent,
            |t| t.on_accent,
        ),
        (_, true) => (tr(lang, Key::TileRecorded), |t| t.accent, |t| t.on_accent),
        (_, false) => (
            tr(lang, Key::TileNotRecorded),
            |t| t.panel2_creator,
            |t| t.ink,
        ),
    }
}

fn tile_press(c: &mut Creator, m: &Model, which: Which) {
    if recording(m) {
        c.notices.push(Key::ToastStopToChange);
        return;
    }
    match which {
        Which::Console => {}
        Which::Camera => {
            if m.camera.chosen() {
                c.actions.push(Action::SelectCamera(None));
            } else {
                c.picking = Some(Which::Camera);
            }
        }
        Which::Mic => c.actions.push(Action::ToggleMic),
    }
}

fn pick_device(c: &mut Creator, m: &Model, which: Which) {
    if recording(m) {
        c.notices.push(Key::ToastStopToChange);
        return;
    }
    c.picking = Some(which);
}

/// Four bands of `behind_video` around the picture, so it shows whole.
fn bands(ui: &mut Ui, t: &Theme, view: Rect, pic: Option<Rect>) {
    let pic = pic.unwrap_or_else(|| fit(view, 16.0 / 9.0));
    let band = t.behind_video;
    for r in [
        Rect::new(view.x, view.y, view.w, pic.y - view.y),
        Rect::new(
            view.x,
            pic.y + pic.h,
            view.w,
            view.y + view.h - pic.y - pic.h,
        ),
        Rect::new(view.x, pic.y, pic.x - view.x, pic.h),
        Rect::new(pic.x + pic.w, pic.y, view.x + view.w - pic.x - pic.w, pic.h),
    ] {
        if r.w > 0.5 && r.h > 0.5 {
            ui.rect(r, band);
        }
    }
}

fn camera_view(c: &mut Creator, ui: &mut Ui, m: &Model, view: Rect) {
    let t = &m.theme;
    // With no camera chosen there is none to be disconnected.
    let message = if m.camera.chosen() {
        message_key(m.camera.state)
    } else {
        Some(Key::SourceNoCamera)
    };
    match message {
        None => {
            let pic = fit(view, 16.0 / 9.0);
            bands(ui, t, view, Some(pic));
            c.views.camera = Some(pic);
            super::draw_guide(ui, t, pic);
        }
        Some(key) => {
            ui.rect(view, t.behind_video);
            centered(
                ui,
                view,
                tr(m.lang, key),
                BODY,
                // Dark in both themes, so the words are light in both.
                t.on_rec.with_alpha(0.7),
                view.w - rem(2.0),
            );
        }
    }
}

fn mic_bars(c: &mut Creator, ui: &mut Ui, m: &Model, view: Rect) {
    let t = &m.theme;
    ui.rect(view, t.panel2_creator);
    let (bw, gap) = (rem(0.5), rem(0.5));
    let count = ((view.w - 2.0 * rem(2.0)) / (bw + gap)).floor().max(1.0) as usize;
    let off = m.mic.state == MicState::Off;
    let mid = view.y + view.h / 2.0;
    let usable = view.h - rem(1.0);
    let skip = c.levels.len().saturating_sub(count);
    let shown: Vec<f32> = c.levels.iter().skip(skip).copied().collect();
    let mut x = view.x + view.w - rem(2.0) - bw;
    for level in shown.iter().rev() {
        let h = if off {
            rem(0.5)
        } else {
            (level * usable).max(rem(0.5))
        };
        ui.rect(Rect::new(x, mid - h / 2.0, bw, h), t.accent_ink);
        x -= bw + gap;
    }
}

fn device_list(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, which: Which, view: Rect) {
    let t = &m.theme;
    ui.rect(view, t.panel2_creator);
    let row_h = rem(3.0);
    let back = Rect::new(view.x, view.y, view.w, row_h);
    let back_label = tr(m.lang, Key::TileBack);
    let st = ui
        .focus
        .state(ID_BACK, back, back_label, hovered(p, back), true);
    button::text(ui, t, back, back_label, true, st);
    c.areas.push(back);
    if c.clicked(ID_BACK, back, p) || ui.focus.take_press(ID_BACK) {
        c.picking = None;
        return;
    }
    let mut items: Vec<(String, bool, Action)> = Vec::new();
    match which {
        Which::Mic => {
            for (i, name) in m.mic_devices.iter().enumerate() {
                items.push((
                    name.clone(),
                    m.mic_selected == Some(i),
                    Action::SelectMic(i),
                ));
            }
        }
        _ => {
            for row in rows(m) {
                if let Row::Item {
                    pick,
                    label,
                    current,
                } = row
                {
                    let camera = matches!(pick, Pick::Camera(_));
                    if camera == (which == Which::Camera) {
                        items.push((label, current, pick.action()));
                    }
                }
            }
        }
    }
    let mut y = view.y + row_h + rem(0.5);
    for (i, (label, current, action)) in items.into_iter().enumerate() {
        let r = Rect::new(view.x, y, view.w, row_h);
        if r.y + r.h > view.y + view.h {
            break;
        }
        let id = ID_ROW + i as u32;
        let st = ui.focus.state(id, r, &label, hovered(p, r), true);
        let inner = list_row::draw(ui, t, AppMode::Creator, r, current, st);
        let fitted = crate::fit::fit_text(ui, &label, ROW_STRONG.style, inner.w);
        let ty = r.y + (r.h - ROW_STRONG.measure(ui, &fitted).1) / 2.0;
        ROW_STRONG.draw(ui, &fitted, inner.x, ty, t.ink);
        c.areas.push(r);
        if c.clicked(id, r, p) || ui.focus.take_press(id) {
            c.actions.push(action);
            c.picking = None;
        }
        y += row_h + rem(0.5);
    }
    if which == Which::Camera && m.camera.chosen() {
        // The delay of the camera, a step at a time.
        let r = Rect::new(view.x, (view.y + view.h - row_h).max(y), view.w, row_h);
        ui.rect(r, t.panel);
        let label =
            tr(m.lang, Key::CameraDelayValue).replace("{n}", &m.camera.delay_ms.to_string());
        let ly = r.y + (r.h - BODY.measure(ui, &label).1) / 2.0;
        BODY.draw(ui, &label, r.x + rem(2.0), ly, t.ink);
        for (i, (glyph, step)) in [("−", -1), ("+", 1)].into_iter().enumerate() {
            let b = Rect::new(
                r.x + r.w - rem(2.0) - rem(3.0) * (2 - i) as f32 - rem(0.5) * (1 - i) as f32,
                r.y,
                rem(3.0),
                row_h,
            );
            let id = ID_ROW + 90 + i as u32;
            let st = ui.focus.state(id, b, &label, hovered(p, b), true);
            button::text(ui, t, b, glyph, true, st);
            c.areas.push(b);
            if c.clicked(id, b, p) || ui.focus.take_press(id) {
                c.actions.push(Action::CameraDelay(step));
            }
        }
    }
}

pub(super) use super::footer::footer;

/// What stands where the camera's picture would be, if it cannot be shown.
fn message_key(state: luminifex_domain::camera::CameraState) -> Option<Key> {
    use luminifex_domain::camera::CameraState as S;
    match state {
        S::Live => None,
        S::None | S::Absent => Some(Key::CameraAbsent),
        S::Busy => Some(Key::CameraBusy),
        S::Starting => Some(Key::CameraOpening),
        S::NoSignal => Some(Key::CameraNoSignal),
    }
}
