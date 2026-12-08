//! The footer of the Creator: what a take needs, in four pieces.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::settings::REPLAY_STEPS;
use luminifex_domain::take::media_files;
use luminifex_domain::view::{Action, MicState, Model, RecState, ReplayState};

use super::layout::{save_parts, Layout};
use super::mic_choice;
use super::Creator;
use crate::arena::type_scale::{BODY, DATA, ROW_STRONG};
use crate::arena::{button, centered, record_icon};
use crate::input::Pointer;
use crate::rec::clock_label;
use crate::{icons, Rect, Ui};

const ID_SAVE: u32 = 330;
const ID_RECORD: u32 = 331;
const ID_PLAY: u32 = 332;
const ID_SHORTER: u32 = 333;
const ID_LONGER: u32 = 334;

/// «30 s», «2 min», «1 min 30 s».
pub fn keep_label(seconds: u32) -> String {
    match (seconds / 60, seconds % 60) {
        (0, s) => format!("{s} s"),
        (m, 0) => format!("{m} min"),
        (m, s) => format!("{m} min {s} s"),
    }
}

/// «1:12», «15:00».
pub(super) fn minutes_seconds(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The line under «Save clip»: how much of the replay there is already, so it
/// is known from when a clip has the whole length. Without a replay running,
/// or during a take, what the button saves.
pub fn save_help(m: &Model) -> String {
    let keep = m.replay.keep_seconds;
    let counts = m.replay.state == ReplayState::Recording && m.rec.state == RecState::Idle;
    if !counts {
        return key_or(m, &m.replay.hotkey, Key::FooterLast, &keep_label(keep));
    }
    let held = m.replay.buffered_seconds.max(0.0);
    if held < keep.saturating_sub(1) as f32 {
        return tr(m.lang, Key::FooterReplayFilling)
            .replace("{t}", &minutes_seconds(held as u32))
            .replace("{total}", &minutes_seconds(keep));
    }
    key_or(
        m,
        &m.replay.hotkey,
        Key::FooterReplayReady,
        &minutes_seconds(keep),
    )
}

/// «45 min», «2 h 10 min».
pub fn minutes_label(minutes: u64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// How many files the take writes, as the summary says it.
pub fn files_text(m: &Model) -> String {
    let n = media_files(
        m.take.game_sound,
        m.camera.chosen(),
        m.mic.state != MicState::Off,
    );
    if n == 1 {
        tr(m.lang, Key::FilesOne).to_owned()
    } else {
        tr(m.lang, Key::FilesMany).replace("{n}", &n.to_string())
    }
}

fn key_or(m: &Model, hotkey: &str, key: Key, t: &str) -> String {
    if hotkey.is_empty() && key == Key::FooterReplayReady {
        tr(m.lang, key).replace(", {key}", "").replace("{t}", t)
    } else if hotkey.is_empty() {
        t.to_owned()
    } else {
        tr(m.lang, key).replace("{t}", t).replace("{key}", hotkey)
    }
}

/// How many files the take writes and, with room, how they line up.
fn summary_text(ui: &mut Ui, m: &Model, parts: &mic_choice::Parts) {
    let (t, at) = (&m.theme, parts.summary);
    let files = files_text(m);
    let (fh, dh) = (ROW_STRONG.measure(ui, &files).1, DATA.measure(ui, "Ag").1);
    let pad = rem(if parts.roomy { 2.0 } else { 1.0 });
    let inner = (at.w - 2.0 * pad).max(0.0);
    let files = crate::fit::fit_text(ui, &files, ROW_STRONG.style, inner);
    if !parts.roomy {
        ROW_STRONG.draw(ui, &files, at.x + pad, at.y + (at.h - fh) / 2.0, t.ink);
        return;
    }
    let top = at.y + (at.h - fh - dh) / 2.0;
    ROW_STRONG.draw(ui, &files, at.x + pad, top, t.ink);
    let sub = tr(m.lang, Key::FilesUnmixed);
    let sub = crate::fit::fit_text(ui, sub, DATA.style, inner);
    DATA.draw(ui, &sub, at.x + pad, top + fh, t.ink_dim);
}

pub(super) fn footer(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, l: &Layout) {
    let t = &m.theme;
    let lang = m.lang;
    let hover = |r: Rect| p.pos.is_some_and(|(x, y)| r.contains(x, y));
    let [summary, save, record, play] = l.footer;
    let recording = m.rec.state != RecState::Idle;

    // What the take writes, and which microphone it keeps.
    ui.rect(summary, t.panel);
    let parts = mic_choice::parts(summary);
    summary_text(ui, m, &parts);
    mic_choice::draw(c, ui, m, p, &parts);

    // Save clip, and beside it how long the clip is.
    let [save, shorter, length, longer] = save_parts(save);
    let keep = m.replay.keep_seconds;
    let beside = Rect::new(
        save.x + save.w,
        save.y,
        longer.x + longer.w - shorter.x,
        save.h,
    );
    ui.rect(beside, t.panel);
    centered(ui, length, &minutes_seconds(keep), BODY, t.ink, length.w);
    for (id, r, glyph, name, delta, enabled) in [
        (
            ID_SHORTER,
            shorter,
            icons::MINUS,
            Key::FooterShorterClip,
            -1,
            keep > REPLAY_STEPS[0],
        ),
        (
            ID_LONGER,
            longer,
            icons::PLUS,
            Key::FooterLongerClip,
            1,
            !m.replay.at_limit,
        ),
    ] {
        let st = ui.focus.state(id, r, tr(lang, name), hover(r), enabled);
        button::icon(ui, t, r, glyph, st);
        c.areas.push(r);
        let pressed = c.clicked(id, r, p) || ui.focus.take_press(id);
        if pressed && enabled {
            c.actions.push(Action::ReplayLength(delta));
        }
    }
    let last = save_help(m);
    let title = tr(lang, Key::FooterSaveClip).to_uppercase();
    let st = ui.focus.state(ID_SAVE, save, &title, hover(save), true);
    button::secondary(ui, t, save, &title, Some(&last), st, 0.0);
    c.areas.push(save);
    if c.clicked(ID_SAVE, save, p) || ui.focus.take_press(ID_SAVE) {
        c.actions.push(Action::SaveReplay);
    }

    // Just record.
    let st = ui.focus.state(
        ID_RECORD,
        record,
        tr(lang, Key::FooterJustRecord),
        hover(record),
        true,
    );
    let key = &m.replay.record_hotkey;
    // The icon takes the left; the texts start after it.
    let inner = Rect::new(
        record.x + rem(5.0),
        record.y,
        (record.w - rem(5.0)).max(0.0),
        record.h,
    );
    if recording {
        let help = key_or(m, key, Key::FooterStop, "");
        ui.rect(record, t.rec);
        button::recording(
            ui,
            t,
            inner,
            &clock_label(m.rec.seconds),
            Some(&help),
            st,
            0.0,
        );
        record_icon::draw(
            ui,
            t,
            record.x + rem(2.0) + rem(1.5),
            record.y + record.h / 2.0,
            true,
        );
    } else {
        let help = match m.take.minutes_left {
            Some(min) => key_or(m, key, Key::FooterLeft, &minutes_label(min)),
            None => key.clone(),
        };
        let title = tr(lang, Key::FooterJustRecord).to_uppercase();
        let help = (!help.is_empty()).then_some(help);
        ui.rect(record, t.panel);
        button::secondary(ui, t, inner, &title, help.as_deref(), st, 0.0);
        record_icon::draw(
            ui,
            t,
            record.x + rem(2.0) + rem(1.5),
            record.y + record.h / 2.0,
            false,
        );
    }
    c.areas.push(record);
    if c.clicked(ID_RECORD, record, p) || ui.focus.take_press(ID_RECORD) {
        c.actions.push(Action::ToggleRecord);
    }

    // Play and record.
    let (title, help) = if recording {
        (Key::FooterBackToGame, Key::FooterStillRecording)
    } else {
        (Key::FooterPlayRecord, Key::FooterFullSeparate)
    };
    let title = tr(lang, title).to_uppercase();
    let st = ui.focus.state(ID_PLAY, play, &title, hover(play), true);
    button::primary(ui, t, play, &title, Some(tr(lang, help)), st, 0.0);
    c.areas.push(play);
    if c.clicked(ID_PLAY, play, p) || ui.focus.take_press(ID_PLAY) {
        if !recording {
            c.actions.push(Action::ToggleRecord);
        }
        c.actions.push(Action::ToggleFullscreen);
    }
}
