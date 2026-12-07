//! A row of a list: the active one has the second panel of the mode and the
//! bar of 4 px in `accent_ink`; the others, `panel`.

use luminifex_domain::design::{rem, BAR};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Theme;

use super::{bar, focus_outline, State};
use crate::{Rect, Ui};

/// Padding at the sides, in rem.
const SIDE: f32 = 2.0;

/// Draws the row and returns the rectangle left for its content (2 rem at
/// each side, and above the bar so it never covers a text).
pub fn draw(ui: &mut Ui, t: &Theme, mode: AppMode, r: Rect, active: bool, state: State) -> Rect {
    let state = state.effective();
    ui.rect(r, 0.0, if active { t.panel2(mode) } else { t.panel });
    if active {
        bar(ui, r, t.accent_ink);
    }
    if state.focused {
        focus_outline(ui, r, t.ink);
    }
    Rect::new(
        r.x + rem(SIDE),
        r.y,
        (r.w - 2.0 * rem(SIDE)).max(0.0),
        (r.h - BAR).max(0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    const R: Rect = Rect::new(0.0, 0.0, 288.0, 64.0);

    #[test]
    fn the_active_row_has_the_panel_of_its_mode_and_the_bar() {
        let (mut ui, t) = (ui(), dark());
        draw(&mut ui, &t, AppMode::Studio, R, true, State::IDLE);
        assert!(uses(&ui, t.panel2_studio) && uses(&ui, t.accent_ink));
        assert!(!leaves(&ui, R), "the bar is inside the height");
    }

    #[test]
    fn an_inactive_row_is_a_plain_panel_without_a_bar() {
        let (mut ui, t) = (ui(), dark());
        draw(&mut ui, &t, AppMode::Studio, R, false, State::IDLE);
        assert!(uses(&ui, t.panel) && !uses(&ui, t.accent_ink));
    }

    #[test]
    fn the_content_leaves_two_rem_at_the_sides_and_the_bar_free() {
        let (mut ui, t) = (ui(), dark());
        let inner = draw(&mut ui, &t, AppMode::Creator, R, true, State::IDLE);
        assert_eq!((inner.x, inner.w), (32.0, 224.0));
        assert_eq!(inner.h, 60.0);
    }
}
