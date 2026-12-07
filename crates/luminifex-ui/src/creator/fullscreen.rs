//! The Creator over the game, in full screen: one layer that hides when
//! nothing moves. At the top right, a monitor of the camera that only you see;
//! at the bottom left, the state of each source and the way out; at the bottom
//! right, save a clip and stop (or record everything).

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::view::{Action, MicState, Model, RecState};

use super::{Creator, Views};
use crate::arena::autohide::Keep;
use crate::arena::type_scale::{BODY, DATA, SECTION};
use crate::arena::{focus_outline, status_dot};
use crate::input::Pointer;
use crate::rec::clock_label;
use crate::{Rect, Ui};

const ID_EXIT: u32 = 340;
const ID_SAVE: u32 = 341;
const ID_RECORD: u32 = 342;
const ID_MONITOR: u32 = 343;

/// With the layer away, the take still says it is going: a dot and its clock
/// at the top left. A fault notice says more and takes its place.
fn small_clock(ui: &mut Ui, m: &Model) {
    let t = &m.theme;
    let clock = clock_label(m.rec.seconds);
    let (width, line_h) = DATA.measure(ui, &clock);
    let piece = Rect::new(0.0, rem(2.0), width + rem(1.0) * 2.0 + rem(1.5), rem(3.0));
    ui.rect(piece, t.panel_viewer);
    let top = piece.y + (piece.h - rem(1.0)) / 2.0;
    ui.rect(Rect::new(rem(1.0), top, rem(1.0), rem(1.0)), t.rec_dot);
    let text_y = piece.y + (piece.h - line_h) / 2.0;
    DATA.draw(ui, &clock, rem(2.5), text_y, t.ink);
}

/// The monitor's picture: 19 rem wide, 16:9.
pub fn monitor_view(window: (f32, f32)) -> Rect {
    let w = rem(19.0);
    Rect::new(window.0 - w, rem(2.0), w, w * 9.0 / 16.0)
}

fn status_items(m: &Model) -> Vec<(String, status_dot::Dot)> {
    use status_dot::Dot;
    let tr = |k| tr(m.lang, k).to_owned();
    let trouble = &m.take.troubles;
    let mut items = vec![if trouble.game {
        (tr(Key::FaultGame), Dot::Off)
    } else {
        (tr(Key::TileConsole), Dot::Ready)
    }];
    if m.camera.chosen() {
        items.push(if trouble.camera {
            (tr(Key::FaultCamera), Dot::Off)
        } else {
            (tr(Key::TileCamera), Dot::Ready)
        });
    }
    items.push(if m.mic.state == MicState::Off {
        (tr(Key::TakeMicOff), Dot::Off)
    } else if trouble.mic {
        (tr(Key::FaultMic), Dot::Off)
    } else {
        (tr(Key::TileMic), Dot::Ready)
    });
    items
}

pub(super) fn draw(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, dt: f32) {
    let t = &m.theme;
    let lang = m.lang;
    let (w, h) = ui.logical_size();
    let moved = p.pos != c.last_pos || p.just_pressed || p.wheel != 0.0;
    c.last_pos = p.pos;
    let keep = Keep {
        dragging: false,
        focus_inside: ui.focus.is_active(),
        always: c.always,
    };
    c.hide.update(dt, moved, keep, true);
    let input = c.hide.takes_input();
    let hover = |r: Rect| input && p.pos.is_some_and(|(x, y)| r.contains(x, y));
    let (edge, gap, bar_h) = (rem(2.0), rem(0.5), rem(4.0));

    // Bottom left: the state of the sources and the way out.
    let items = status_items(m);
    let mut widths = Vec::new();
    for (name, _) in &items {
        widths.push(rem(1.0) + rem(0.5) + BODY.measure(ui, name).0);
    }
    let state_w =
        2.0 * rem(2.0) + widths.iter().sum::<f32>() + rem(2.0) * (items.len() as f32 - 1.0);
    let exit_label = format!("{} [F]", tr(lang, Key::FsExit).to_uppercase());
    let exit_w = SECTION.measure(ui, &exit_label).0 + 2.0 * rem(2.0);
    let exit = Rect::new(0.0, h - edge - bar_h, exit_w, bar_h);
    let state = Rect::new(0.0, exit.y - gap - rem(3.0), state_w, rem(3.0));

    // Bottom right: save and stop or record.
    let recording = m.rec.state != RecState::Idle;
    let save_label = tr(lang, Key::FooterSaveClip).to_uppercase();
    let main_label = if recording {
        format!(
            "{} {}",
            tr(lang, Key::FsStop).to_uppercase(),
            clock_label(m.rec.seconds)
        )
    } else {
        tr(lang, Key::FsRecordAll).to_uppercase()
    };
    let main_w = rem(15.0).max(SECTION.measure(ui, &main_label).0 + 2.0 * rem(2.0));
    let save_w = SECTION.measure(ui, &save_label).0 + 2.0 * rem(2.0);
    let main = Rect::new(w - main_w, h - edge - bar_h, main_w, bar_h);
    let save = Rect::new(main.x - gap - save_w, main.y, save_w, bar_h);

    // The monitor.
    let monitor = (m.camera.show && m.camera.chosen()).then(|| {
        let view = monitor_view((w, h));
        let note = tr(lang, Key::FsMonitorNote);
        let note_h = BODY.measure(ui, note).1 + 2.0 * rem(1.0);
        (view, Rect::new(view.x, view.y + view.h, view.w, note_h))
    });

    let mut all = exit.union(state).union(main).union(save);
    if let Some((v, n)) = monitor {
        all = all.union(v).union(n);
    }
    let away = c.hide.offset(all, (w, h));
    ui.set_offset(away.0, away.1);

    // Draw.
    ui.rect(state, t.panel);
    let mut x = state.x + rem(2.0);
    for (i, ((name, dot), width)) in items.iter().zip(&widths).enumerate() {
        // The camera's state is also the button of its monitor.
        if i == 1 && m.camera.chosen() {
            let button = Rect::new(x - rem(0.5), state.y, width + rem(1.0), state.h);
            let key = if m.camera.show {
                Key::FsHideMonitor
            } else {
                Key::FsShowMonitor
            };
            let st = ui
                .focus
                .state(ID_MONITOR, button, tr(lang, key), hover(button), input);
            if st.hover {
                ui.rect(button, t.ink.with_alpha(0.1));
            }
            if st.focused {
                focus_outline(ui, button, t.ink);
            }
            if input {
                c.areas.push(button);
                if c.clicked(ID_MONITOR, button, p) || ui.focus.take_press(ID_MONITOR) {
                    c.actions.push(Action::ToggleCameraView);
                }
            }
        }
        let side = status_dot::draw(ui, t, *dot, x, state.y + (state.h - rem(1.0)) / 2.0);
        let ny = state.y + (state.h - BODY.measure(ui, name).1) / 2.0;
        BODY.draw(ui, name, x + side + rem(0.5), ny, t.ink);
        x += width + rem(2.0);
    }
    for (id, r, label, fill, ink, action) in [
        (
            ID_EXIT,
            exit,
            exit_label.as_str(),
            t.panel,
            t.ink,
            Action::ToggleFullscreen,
        ),
        (
            ID_SAVE,
            save,
            save_label.as_str(),
            t.panel,
            t.ink,
            Action::SaveReplay,
        ),
        (
            ID_RECORD,
            main,
            main_label.as_str(),
            if recording { t.rec } else { t.accent },
            if recording { t.on_rec } else { t.on_accent },
            Action::ToggleRecord,
        ),
    ] {
        let st = ui.focus.state(id, r, label, hover(r), input);
        ui.rect(r, fill);
        let lh = SECTION.measure(ui, label).1;
        let lw = SECTION.measure(ui, label).0;
        SECTION.draw(
            ui,
            label,
            r.x + (r.w - lw) / 2.0,
            r.y + (r.h - lh) / 2.0,
            ink,
        );
        if st.focused {
            focus_outline(ui, r, ink);
        }
        if input {
            c.areas.push(r);
        }
        if input && (c.clicked(id, r, p) || ui.focus.take_press(id)) {
            c.actions.push(action);
        }
    }
    if let Some((view, note)) = monitor {
        ui.rect(note, t.panel);
        let text = tr(lang, Key::FsMonitorNote);
        let fitted = crate::fit::fit_text(ui, text, BODY.style, note.w - 2.0 * rem(2.0));
        BODY.draw(ui, &fitted, note.x + rem(2.0), note.y + rem(1.0), t.ink);
        if c.hide.is_visible() {
            c.views.camera = Some(Rect::new(view.x + away.0, view.y + away.1, view.w, view.h));
            super::draw_guide(ui, t, view);
        }
    }
    ui.set_offset(0.0, 0.0);
    if recording && !c.hide.is_visible() && m.take.troubles.first().is_none() {
        small_clock(ui, m);
    }
    c.views = Views {
        console: None,
        ..c.views
    };
}
