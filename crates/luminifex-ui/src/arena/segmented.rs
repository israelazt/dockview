//! Contiguous options: one is chosen. The chosen one is `accent` with the ink
//! of the accent in 800; the others, the second panel of the mode with the
//! text in 600. The weight goes with the colour, so the colour is not alone.

use luminifex_domain::design::{rem, CONTROL_COMPACT};
use luminifex_domain::theme::Theme;

use luminifex_domain::navigation::AppMode;

use super::type_scale::{BODY, BODY_ACTIVE};
use super::{centered, focus_outline};
use crate::{Rect, Ui};

/// The height of the options.
pub fn height() -> f32 {
    rem(CONTROL_COMPACT)
}

/// Splits `r` into `n` equal rectangles, one next to the other.
pub fn cells(r: Rect, n: usize) -> Vec<Rect> {
    let w = r.w / n.max(1) as f32;
    (0..n)
        .map(|i| Rect::new(r.x + w * i as f32, r.y, w, r.h))
        .collect()
}

/// The option the pointer is over and the one the keyboard focus is on.
#[derive(Debug, Clone, Copy, Default)]
pub struct On {
    pub hover: Option<usize>,
    pub focus: Option<usize>,
}

/// Draws the options and returns where each one is, for the hits.
pub fn draw(
    ui: &mut Ui,
    t: &Theme,
    mode: AppMode,
    r: Rect,
    labels: &[&str],
    chosen: usize,
    point: On,
) -> Vec<Rect> {
    let spots = cells(r, labels.len());
    for (i, (spot, label)) in spots.iter().zip(labels).enumerate() {
        let on = i == chosen;
        let (fill, ink, ty) = if on {
            (t.accent, t.on_accent, BODY_ACTIVE)
        } else {
            (t.panel2(mode), t.ink, BODY)
        };
        ui.rect(*spot, 0.0, fill);
        if point.hover == Some(i) && !on {
            ui.set_opacity(0.75);
        }
        centered(ui, *spot, label, ty, ink, (spot.w - rem(2.0)).max(0.0));
        ui.set_opacity(1.0);
        if point.focus == Some(i) {
            focus_outline(ui, *spot, ink);
        }
    }
    spots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    const R: Rect = Rect::new(0.0, 0.0, 480.0, 48.0);

    #[test]
    fn the_options_touch_each_other_and_fill_the_width() {
        let spots = cells(R, 3);
        assert_eq!(spots.len(), 3);
        assert_eq!(spots[0].x + spots[0].w, spots[1].x);
        assert_eq!(spots[2].x + spots[2].w, R.x + R.w);
        assert!(spots.iter().all(|s| s.h == height() && s.h == 48.0));
    }

    #[test]
    fn the_chosen_one_is_the_accent_and_the_rest_the_panel_of_the_mode() {
        let (mut ui, t) = (ui(), dark());
        draw(
            &mut ui,
            &t,
            AppMode::Creator,
            R,
            &["Suave", "Corte"],
            0,
            On::default(),
        );
        assert!(uses(&ui, t.accent) && uses(&ui, t.on_accent));
        assert!(uses(&ui, t.panel2_creator) && !uses(&ui, t.panel2_studio));
        assert!(!leaves(&ui, R));
    }

    #[test]
    fn another_mode_uses_the_other_second_panel() {
        let (mut ui, t) = (ui(), dark());
        draw(
            &mut ui,
            &t,
            AppMode::Studio,
            R,
            &["A", "B"],
            1,
            On::default(),
        );
        assert!(uses(&ui, t.panel2_studio));
    }

    #[test]
    fn the_focused_option_gets_the_outline_inside_it() {
        let (mut ui, t) = (ui(), dark());
        let spots = draw(
            &mut ui,
            &t,
            AppMode::Studio,
            R,
            &["A", "B"],
            0,
            On {
                hover: None,
                focus: Some(1),
            },
        );
        assert!(uses(&ui, t.ink));
        assert!(!leaves(&ui, R));
        assert_eq!(spots.len(), 2);
    }

    #[test]
    fn long_labels_are_shortened_to_their_option() {
        let (mut ui, t) = (ui(), dark());
        let r = Rect::new(0.0, 0.0, 120.0, 48.0);
        draw(
            &mut ui,
            &t,
            AppMode::Studio,
            r,
            &["Una opción larguísima", "Otra más larga todavía"],
            0,
            On::default(),
        );
        assert!(!leaves(&ui, r));
    }
}
