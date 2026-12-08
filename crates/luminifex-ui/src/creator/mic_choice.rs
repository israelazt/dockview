//! «Microphone: Direct · Dictifex», in the first piece of the Creator's footer,
//! beside what the take writes: whether what is saved next also gets its voice
//! cleaned, and how the cleanings are going.

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::view::{Action, Model};
use luminifex_domain::voice_clean::{MicChoice, Readiness};

use super::Creator;
use crate::arena::focus_outline;
use crate::arena::type_scale::{BODY, BODY_ACTIVE, DATA};
use crate::input::Pointer;
use crate::{icons, Rect, Ui};

pub(super) const ID_DIRECT: u32 = 335;
pub(super) const ID_DICTIFEX: u32 = 336;

/// From this width of the piece (in rem) the choice sits beside the summary;
/// below it, under.
const ROOMY: f32 = 32.0;
/// The width of the choice when it sits beside.
const BESIDE: f32 = 14.0;
const PAD: f32 = 1.0;
const OPTION_H: f32 = 2.25;
const LABEL_H: f32 = 1.25;
/// The size of an option's icon and its gap to the word.
const ICON: f32 = 1.0;
const ICON_GAP: f32 = 0.375;

/// Where each part of the piece goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parts {
    /// What the take writes.
    pub summary: Rect,
    /// «Microphone», and how the cleanings go.
    pub label: Rect,
    pub direct: Rect,
    pub dictifex: Rect,
    pub roomy: bool,
}

pub fn parts(piece: Rect) -> Parts {
    let roomy = piece.w >= rem(ROOMY);
    let (pad, option, label) = (rem(PAD), rem(OPTION_H), rem(LABEL_H));
    let (x, width) = if roomy {
        (piece.x + piece.w - rem(BESIDE) - pad, rem(BESIDE))
    } else {
        (piece.x + pad, (piece.w - 2.0 * pad).max(0.0))
    };
    let (summary, label_y) = if roomy {
        let room = (x - piece.x - pad).max(0.0);
        let summary = Rect::new(piece.x, piece.y, room, piece.h);
        (summary, piece.y + (piece.h - label - option) / 2.0)
    } else {
        // Three lines: the summary, the label and the options.
        let line = rem(LABEL_H);
        let top = piece.y + (piece.h - line - label - option) / 2.0;
        (Rect::new(piece.x, top, piece.w, line), top + line)
    };
    let half = width / 2.0;
    Parts {
        summary,
        label: Rect::new(x, label_y, width, label),
        direct: Rect::new(x, label_y + label, half, option),
        dictifex: Rect::new(x + half, label_y + label, half, option),
        roomy,
    }
}

/// What the line over the options says: its name, or why Dictifex cannot be
/// chosen.
pub fn label_key(readiness: Option<Readiness>) -> Key {
    match readiness {
        Some(Readiness::Missing) => Key::VoiceInstallShort,
        Some(Readiness::Old(_)) => Key::VoiceUpdateShort,
        _ => Key::VoiceMicLabel,
    }
}

/// The whole instruction when Dictifex cannot be chosen, for whoever reads the
/// focused option.
fn help_key(readiness: Option<Readiness>) -> Option<Key> {
    match readiness {
        Some(Readiness::Missing) => Some(Key::VoiceDictifexMissing),
        Some(Readiness::Old(_)) => Some(Key::VoiceDictifexOld),
        _ => None,
    }
}

/// «Dictifex 1/3», while there are cleanings.
pub fn badge(progress: Option<(usize, usize)>) -> Option<String> {
    progress.map(|(now, total)| format!("Dictifex {now}/{total}"))
}

struct Cell<'a> {
    id: u32,
    rect: Rect,
    glyph: char,
    word: &'a str,
    choice: MicChoice,
    /// It can be used now.
    usable: bool,
}

pub(super) fn draw(c: &mut Creator, ui: &mut Ui, m: &Model, p: &Pointer, parts: &Parts) {
    let (t, lang, voice) = (&m.theme, m.lang, m.voice);
    let room = parts.label.w;
    let badge = badge(voice.progress);
    let taken = badge.as_ref().map_or(0.0, |b| DATA.measure(ui, b).0);
    let label = tr(lang, label_key(voice.readiness));
    let label = crate::fit::fit_text(ui, label, DATA.style, (room - taken - rem(0.5)).max(0.0));
    DATA.draw(ui, &label, parts.label.x, parts.label.y, t.ink_dim);
    if let Some(badge) = badge {
        let x = parts.label.x + room - taken;
        DATA.draw(ui, &badge, x, parts.label.y, t.accent_ink);
    }

    let ready = help_key(voice.readiness).is_none();
    let options = [
        Cell {
            id: ID_DIRECT,
            rect: parts.direct,
            glyph: icons::MIC,
            word: tr(lang, Key::VoiceDirect),
            choice: MicChoice::Direct,
            usable: true,
        },
        Cell {
            id: ID_DICTIFEX,
            rect: parts.dictifex,
            glyph: icons::SPARKLES,
            word: "Dictifex",
            choice: MicChoice::Dictifex,
            usable: ready,
        },
    ];
    for o in options {
        let hover = p.pos.is_some_and(|(x, y)| o.rect.contains(x, y));
        // An option that cannot be used still answers: pressing it looks for
        // Dictifex again and says how to get it.
        let name = match help_key(voice.readiness).filter(|_| !o.usable) {
            Some(key) => format!("{}. {}", o.word, tr(lang, key)),
            None => format!("{}: {}", tr(lang, Key::VoiceMicLabel), o.word),
        };
        let st = ui.focus.state(o.id, o.rect, &name, hover, true);
        let on = voice.mic == o.choice;
        let (fill, ink) = if on {
            (t.accent, t.on_accent)
        } else {
            (t.panel2(AppMode::Creator), t.ink)
        };
        ui.rect(o.rect, fill);
        if !o.usable {
            ui.set_opacity(0.4);
        } else if hover && !on {
            ui.set_opacity(0.75);
        }
        face(ui, &o, on, ink);
        ui.set_opacity(1.0);
        if st.focused {
            focus_outline(ui, o.rect, ink);
        }
        c.areas.push(o.rect);
        if c.clicked(o.id, o.rect, p) || ui.focus.take_press(o.id) {
            c.actions.push(Action::SetMicChoice(o.choice));
        }
    }
}

/// The icon and the word, centred; without the icon if both do not fit.
fn face(ui: &mut Ui, o: &Cell<'_>, on: bool, ink: crate::Color) {
    let ty = if on { BODY_ACTIVE } else { BODY };
    let (w, h) = ty.measure(ui, o.word);
    let with_icon = rem(ICON + ICON_GAP) + w;
    let room = (o.rect.w - rem(0.5)).max(0.0);
    let (cx, cy) = o.rect.center();
    let word = crate::fit::fit_text(ui, o.word, ty.style, room);
    let mut x = cx - ty.measure(ui, &word).0 / 2.0;
    if with_icon <= room {
        let left = cx - with_icon / 2.0;
        ui.icon(o.glyph, left + rem(ICON) / 2.0, cy, rem(ICON), ink);
        x = left + rem(ICON + ICON_GAP);
    }
    ty.draw(ui, &word, x, cy - h / 2.0, ink);
}
