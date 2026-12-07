//! Buttons: the main action, the secondary one of the footer, the one that is
//! recording, the text button and the icon button.

use luminifex_domain::design::{rem, CONTROL_COMPACT, ICON, LIFT};
use luminifex_domain::theme::{Color, Theme};

use super::type_scale::{Type, BODY, DATA, PRIMARY, SECTION};
use super::{centered, focus_outline, State};
use crate::{Rect, Ui};

/// Padding at the sides of a big button, in rem.
const SIDE: f32 = 2.0;

/// Where a big button is drawn when the pointer is `lift` (0.0 to 1.0) over
/// it: 4 px higher at the most.
pub fn lifted(r: Rect, lift: f32) -> Rect {
    Rect::new(r.x, r.y - LIFT * lift.clamp(0.0, 1.0), r.w, r.h)
}

/// A title and, under it, a help line; both centred in height as one block.
fn two_lines(
    ui: &mut Ui,
    r: Rect,
    title: (&str, Type),
    help: Option<&str>,
    ink: Color,
    help_ink: Color,
) {
    let pad = rem(SIDE);
    let max_w = (r.w - 2.0 * pad).max(0.0);
    let shown = crate::fit::fit_text(ui, &title.1.shown(title.0), title.1.style, max_w);
    let (_, title_h) = ui.measure(&shown, title.1.style);
    let help_h = help.map_or(0.0, |_| ui.measure("Ag", DATA.style).1);
    let top = r.y + (r.h - title_h - help_h) / 2.0;
    ui.text(&shown, r.x + pad, top, title.1.style, ink);
    if let Some(help) = help {
        let help = crate::fit::fit_text(ui, help, DATA.style, max_w);
        ui.text(&help, r.x + pad, top + title_h, DATA.style, help_ink);
    }
}

fn finish(ui: &mut Ui, t: &Theme, r: Rect, state: State, ink: Color) {
    if state.focused {
        focus_outline(ui, r, ink);
    }
    let _ = t;
}

/// The main action: `accent` fill, 6 rem high, the title in `PRIMARY`.
pub fn primary(
    ui: &mut Ui,
    t: &Theme,
    r: Rect,
    title: &str,
    help: Option<&str>,
    state: State,
    lift: f32,
) {
    let state = state.effective();
    let r = if state.hover { lifted(r, lift) } else { r };
    let (ink, help_ink) = if state.enabled {
        (t.on_accent, t.on_accent)
    } else {
        (t.ink_dim, t.ink_dim)
    };
    ui.rect(r, t.accent);
    two_lines(ui, r, (title, PRIMARY), help, ink, help_ink);
    finish(ui, t, r, state, ink);
}

/// The secondary button of the footer: `panel` fill, the title in `SECTION`.
/// `icon_pad` leaves room at the left for an icon the caller draws.
pub fn secondary(
    ui: &mut Ui,
    t: &Theme,
    r: Rect,
    title: &str,
    help: Option<&str>,
    state: State,
    lift: f32,
) {
    let state = state.effective();
    let r = if state.hover { lifted(r, lift) } else { r };
    let ink = if state.enabled { t.ink } else { t.ink_dim };
    ui.rect(r, t.panel);
    two_lines(ui, r, (title, SECTION), help, ink, t.ink_dim);
    finish(ui, t, r, state, ink);
}

/// The button of what is being recorded: `rec` fill, texts over it.
pub fn recording(
    ui: &mut Ui,
    t: &Theme,
    r: Rect,
    title: &str,
    help: Option<&str>,
    state: State,
    lift: f32,
) {
    let state = state.effective();
    let r = if state.hover { lifted(r, lift) } else { r };
    ui.rect(r, t.rec);
    two_lines(ui, r, (title, SECTION), help, t.on_rec, t.on_rec);
    finish(ui, t, r, state, t.on_rec);
}

/// A text button: 3 rem high, 2 rem at the sides. With `fill`, on `panel`.
/// Returns its width, so a row of them can be laid out.
pub fn text_width(ui: &mut Ui, label: &str) -> f32 {
    // Rounded up, so the label is not cut for a fraction of a pixel.
    BODY.measure(ui, label).0.ceil() + 2.0 * rem(SIDE)
}

pub fn text(ui: &mut Ui, t: &Theme, r: Rect, label: &str, fill: bool, state: State) {
    let state = state.effective();
    if fill {
        ui.rect(r, t.panel);
    }
    let ink = if state.enabled { t.ink } else { t.ink_dim };
    if state.hover {
        ui.set_opacity(0.75);
    }
    centered(ui, r, label, BODY, ink, (r.w - 2.0 * rem(SIDE)).max(0.0));
    ui.set_opacity(1.0);
    finish(ui, t, r, state, ink);
}

/// The square of an icon button: 3 × 3 rem.
pub fn icon_size() -> f32 {
    rem(CONTROL_COMPACT)
}

/// An icon button: the icon at 24 px in the colour of the text; the pointer
/// over it makes it 75 % opaque.
pub fn icon(ui: &mut Ui, t: &Theme, r: Rect, glyph: char, state: State) {
    let state = state.effective();
    let ink = if state.enabled { t.ink } else { t.ink_dim };
    if state.hover {
        ui.set_opacity(0.75);
    }
    let (cx, cy) = r.center();
    ui.icon(glyph, cx, cy, ICON, ink);
    ui.set_opacity(1.0);
    finish(ui, t, r, state, ink);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    fn big() -> Rect {
        Rect::new(100.0, 600.0, 448.0, 96.0)
    }

    #[test]
    fn the_main_action_is_accent_with_the_ink_of_the_accent() {
        let (mut ui, t) = (ui(), dark());
        primary(
            &mut ui,
            &t,
            big(),
            "Jugar y grabar",
            Some("Pantalla completa"),
            State::IDLE,
            0.0,
        );
        assert!(uses(&ui, t.accent) && uses(&ui, t.on_accent));
        assert!(!leaves(&ui, big()));
    }

    #[test]
    fn a_big_button_rises_four_pixels_with_the_pointer_and_not_without() {
        let r = big();
        assert_eq!(lifted(r, 1.0).y, r.y - 4.0);
        assert_eq!(lifted(r, 0.5).y, r.y - 2.0);
        assert_eq!(lifted(r, 0.0), r);
        assert_eq!(lifted(r, 9.0).y, r.y - 4.0, "no more than four");
    }

    #[test]
    fn a_disabled_button_does_not_rise_or_light_up() {
        let (mut ui, t) = (ui(), dark());
        let state = State {
            hover: true,
            focused: true,
            enabled: false,
        };
        primary(&mut ui, &t, big(), "Grabar", None, state, 1.0);
        assert!(!uses(&ui, t.on_accent), "a dim text instead");
        assert!(uses(&ui, t.ink_dim));
        // Nothing above the rectangle: it did not rise, and no focus outline.
        assert!(!leaves(&ui, big()));
    }

    #[test]
    fn the_secondary_button_is_a_panel_and_the_recording_one_is_red() {
        let (mut ui, t) = (ui(), dark());
        secondary(
            &mut ui,
            &t,
            big(),
            "Guardar clip",
            Some("Últimos 30 s"),
            State::IDLE,
            0.0,
        );
        assert!(uses(&ui, t.panel));
        let mut ui2 = super::super::testing::ui();
        recording(
            &mut ui2,
            &t,
            big(),
            "9:33",
            Some("Detener"),
            State::IDLE,
            0.0,
        );
        assert!(uses(&ui2, t.rec) && uses(&ui2, t.on_rec));
    }

    #[test]
    fn the_focus_draws_its_outline_inside_the_button() {
        let (mut ui, t) = (ui(), dark());
        let state = State {
            focused: true,
            ..State::IDLE
        };
        secondary(&mut ui, &t, big(), "Guardar clip", None, state, 0.0);
        assert!(uses(&ui, t.ink), "the outline is in the colour of the text");
        assert!(!leaves(&ui, big()));
    }

    #[test]
    fn a_long_title_is_shortened_and_never_leaves_the_button() {
        let (mut ui, t) = (ui(), dark());
        let r = Rect::new(0.0, 0.0, 200.0, 96.0);
        primary(
            &mut ui,
            &t,
            r,
            "Un título larguísimo que no cabe de ninguna manera",
            None,
            State::IDLE,
            0.0,
        );
        assert!(!leaves(&ui, r));
    }

    #[test]
    fn an_icon_button_is_three_rem_square_and_dims_under_the_pointer() {
        assert_eq!(icon_size(), 48.0);
        let (mut ui, t) = (ui(), dark());
        let r = Rect::new(10.0, 10.0, 48.0, 48.0);
        icon(&mut ui, &t, r, crate::icons::CLOSE, State::hover(true));
        let alpha = ui.vertices().iter().map(|v| v.color[3]).fold(0.0, f32::max);
        assert!((alpha - 0.75).abs() < 0.01, "{alpha}");
        let mut idle = super::super::testing::ui();
        icon(&mut idle, &t, r, crate::icons::CLOSE, State::IDLE);
        assert!(idle.vertices().iter().any(|v| v.color[3] > 0.99));
    }

    #[test]
    fn a_text_button_measures_its_label_and_two_rem_at_each_side() {
        let mut ui = ui();
        let w = text_width(&mut ui, "Foto");
        assert!(w > 64.0 && w < 200.0, "{w}");
    }
}
