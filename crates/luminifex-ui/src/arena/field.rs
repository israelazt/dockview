//! A field of text (renaming, the stream key): 3 rem high, the second panel of
//! the mode, a border of 2 px, 1 rem of padding.

use luminifex_domain::design::{rem, CONTROL_COMPACT, FIELD_BORDER};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Theme;

use super::type_scale::BODY;
use super::{focus_outline, State};
use crate::{Rect, Ui};

const PAD: f32 = 1.0;

/// The height of a field.
pub fn height() -> f32 {
    rem(CONTROL_COMPACT)
}

/// Draws the field with `text` and, when `caret`, the cursor at its end. The
/// text is cut at the left to show its end when it is too long.
pub fn draw(ui: &mut Ui, t: &Theme, mode: AppMode, r: Rect, text: &str, caret: bool, state: State) {
    let state = state.effective();
    ui.panel(r, 0.0, t.panel2(mode), t.field_border, FIELD_BORDER);
    let room = (r.w - 2.0 * rem(PAD) - 2.0 * FIELD_BORDER).max(0.0);
    let chars: Vec<char> = text.chars().collect();
    let mut from = 0;
    while from < chars.len()
        && ui
            .measure(&chars[from..].iter().collect::<String>(), BODY.style)
            .0
            > room
    {
        from += 1;
    }
    let shown: String = chars[from..].iter().collect();
    let (w, h) = ui.measure(&shown, BODY.style);
    let (x, y) = (r.x + rem(PAD), r.y + (r.h - h) / 2.0);
    ui.text(&shown, x, y, BODY.style, t.ink);
    if caret {
        ui.rect(Rect::new(x + w, y + 2.0, 2.0, h - 4.0), 0.0, t.ink);
    }
    if state.focused {
        focus_outline(ui, r, t.ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    const R: Rect = Rect::new(0.0, 0.0, 320.0, 48.0);

    #[test]
    fn a_field_is_three_rem_high_with_a_two_pixel_border() {
        assert_eq!(height(), 48.0);
        let (mut ui, t) = (ui(), dark());
        draw(
            &mut ui,
            &t,
            AppMode::Studio,
            R,
            "Juego + cámara",
            false,
            State::IDLE,
        );
        assert!(uses(&ui, t.field_border) && uses(&ui, t.panel2_studio));
        assert!(!leaves(&ui, R));
    }

    #[test]
    fn a_long_text_shows_its_end_and_stays_inside() {
        let (mut ui, t) = (ui(), dark());
        draw(
            &mut ui,
            &t,
            AppMode::Studio,
            R,
            &"abcdefghij".repeat(10),
            true,
            State::IDLE,
        );
        assert!(!leaves(&ui, R));
    }
}
