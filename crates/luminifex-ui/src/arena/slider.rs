//! A slider: a track of 0.5 rem (full in `accent_ink`, empty in the second
//! panel of the mode), a rectangular handle of 1 × 2 rem in `accent_ink`, and
//! 3 rem of height to press on.

use luminifex_domain::design::{rem, CONTROL_COMPACT};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Theme;

use super::{focus_outline, State};
use crate::{Rect, Ui};

const TRACK_H: f32 = 0.5;
const HANDLE_W: f32 = 1.0;
const HANDLE_H: f32 = 2.0;

/// The height of the area to press on.
pub fn height() -> f32 {
    rem(CONTROL_COMPACT)
}

/// The track inside the area `r`: the handle stays within the area at both ends.
pub fn track(r: Rect) -> Rect {
    let h = rem(TRACK_H);
    Rect::new(
        r.x + rem(HANDLE_W) / 2.0,
        r.y + (r.h - h) / 2.0,
        (r.w - rem(HANDLE_W)).max(0.0),
        h,
    )
}

/// The value (0.0 to 1.0) of a press at `x`.
pub fn value_at(r: Rect, x: f32) -> f32 {
    let tr = track(r);
    if tr.w <= 0.0 {
        return 0.0;
    }
    ((x - tr.x) / tr.w).clamp(0.0, 1.0)
}

pub fn draw(ui: &mut Ui, t: &Theme, mode: AppMode, r: Rect, value: f32, state: State) {
    let state = state.effective();
    let value = value.clamp(0.0, 1.0);
    let tr = track(r);
    let filled = if state.enabled {
        t.accent_ink
    } else {
        t.ink_dim
    };
    ui.rect(tr, 0.0, t.panel2(mode));
    ui.rect(Rect::new(tr.x, tr.y, tr.w * value, tr.h), 0.0, filled);
    let (hw, hh) = (rem(HANDLE_W), rem(HANDLE_H));
    let hx = tr.x + tr.w * value - hw / 2.0;
    ui.rect(Rect::new(hx, r.y + (r.h - hh) / 2.0, hw, hh), 0.0, filled);
    if state.focused {
        focus_outline(ui, r, t.ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    const R: Rect = Rect::new(100.0, 200.0, 320.0, 48.0);

    #[test]
    fn the_track_is_half_a_rem_thick_and_centred() {
        let tr = track(R);
        assert_eq!(tr.h, 8.0);
        assert_eq!(tr.y + tr.h / 2.0, R.y + R.h / 2.0);
        assert_eq!(height(), 48.0);
    }

    #[test]
    fn a_press_gives_a_value_between_zero_and_one() {
        let tr = track(R);
        assert_eq!(value_at(R, tr.x - 50.0), 0.0);
        assert_eq!(value_at(R, tr.x + tr.w + 50.0), 1.0);
        assert!((value_at(R, tr.x + tr.w / 2.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_handle_stays_inside_the_area_at_both_ends() {
        for value in [0.0, 0.5, 1.0] {
            let (mut ui, t) = (ui(), dark());
            draw(&mut ui, &t, AppMode::Studio, R, value, State::IDLE);
            assert!(!leaves(&ui, R), "{value}");
        }
    }

    #[test]
    fn the_full_part_is_the_accent_ink_and_the_empty_one_the_panel_of_the_mode() {
        let (mut ui, t) = (ui(), dark());
        draw(&mut ui, &t, AppMode::Creator, R, 0.4, State::IDLE);
        assert!(uses(&ui, t.accent_ink) && uses(&ui, t.panel2_creator));
    }
}
