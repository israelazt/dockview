//! The icon of recording: at rest a filled red circle (the only one in the
//! interface); recording, a white filled square.

use luminifex_domain::design::ICON_LARGE;
use luminifex_domain::theme::Theme;

use crate::{icons, Rect, Ui};

/// Draws the icon centred on `(cx, cy)`.
pub fn draw(ui: &mut Ui, t: &Theme, cx: f32, cy: f32, recording: bool) {
    if recording {
        ui.rect(
            Rect::new(
                cx - ICON_LARGE / 2.0,
                cy - ICON_LARGE / 2.0,
                ICON_LARGE,
                ICON_LARGE,
            ),
            0.0,
            t.on_rec,
        );
        ui.icon(icons::SQUARE, cx, cy, ICON_LARGE, t.on_rec);
    } else {
        ui.disc(cx, cy, ICON_LARGE, t.rec_dot);
        ui.icon(icons::CIRCLE, cx, cy, ICON_LARGE, t.rec_dot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    #[test]
    fn at_rest_it_is_a_red_circle_and_recording_a_white_square() {
        let t = dark();
        let mut rest = ui();
        draw(&mut rest, &t, 50.0, 50.0, false);
        assert!(uses(&rest, t.rec_dot) && !uses(&rest, t.on_rec));
        let mut on = ui();
        draw(&mut on, &t, 50.0, 50.0, true);
        assert!(uses(&on, t.on_rec) && !uses(&on, t.rec_dot));
    }

    #[test]
    fn it_is_thirty_two_pixels_wide() {
        let mut ui = ui();
        draw(&mut ui, &dark(), 50.0, 50.0, false);
        assert!(!leaves(&ui, Rect::new(34.0, 34.0, 32.0, 32.0)));
    }
}
