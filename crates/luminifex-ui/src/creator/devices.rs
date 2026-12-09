//! The list of devices that replaces a tile's picture while one is chosen.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::view::{Action, Model};

use super::tiles::hovered;
use super::{Creator, Which};
use crate::arena::type_scale::{BODY, ROW_STRONG};
use crate::arena::{button, list_row};
use crate::input::Pointer;
use crate::source_picker::{rows, Pick, Row};
use crate::{Rect, Ui};

const ID_BACK: u32 = 320;
const ID_ROW: u32 = 400;

/// The devices a tile can take, in the place of its picture.
pub(super) fn device_list(
    c: &mut Creator,
    ui: &mut Ui,
    m: &Model,
    p: &Pointer,
    which: Which,
    view: Rect,
) {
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
