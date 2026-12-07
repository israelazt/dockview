//! A switch with its text: one button 3 rem high. On: `accent` with the ink of
//! the accent in 800. Off: the second panel of the mode with the text in 600.
//! The texts come from the caller ("Sí/No", "Activo/Apagado"…).

use luminifex_domain::design::{rem, CONTROL_COMPACT};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Theme;

use super::type_scale::{BODY, BODY_ACTIVE};
use super::{centered, focus_outline, State};
use crate::{Rect, Ui};

/// The height of a switch.
pub fn height() -> f32 {
    rem(CONTROL_COMPACT)
}

pub fn draw(ui: &mut Ui, t: &Theme, mode: AppMode, r: Rect, label: &str, on: bool, state: State) {
    let state = state.effective();
    let (fill, ink, ty) = match (on, state.enabled) {
        (_, false) => (t.panel2(mode), t.ink_dim, BODY),
        (true, true) => (t.accent, t.on_accent, BODY_ACTIVE),
        (false, true) => (t.panel2(mode), t.ink, BODY),
    };
    ui.rect(r, 0.0, fill);
    if state.hover && !on {
        ui.set_opacity(0.75);
    }
    centered(ui, r, label, ty, ink, (r.w - rem(2.0)).max(0.0));
    ui.set_opacity(1.0);
    if state.focused {
        focus_outline(ui, r, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    const R: Rect = Rect::new(0.0, 0.0, 112.0, 48.0);

    #[test]
    fn on_is_the_accent_and_off_the_panel_of_the_mode() {
        let t = dark();
        let mut on = ui();
        draw(&mut on, &t, AppMode::Settings, R, "Sí", true, State::IDLE);
        assert!(uses(&on, t.accent) && uses(&on, t.on_accent));
        let mut off = ui();
        draw(&mut off, &t, AppMode::Settings, R, "No", false, State::IDLE);
        assert!(uses(&off, t.panel2_studio) && !uses(&off, t.accent));
        assert_eq!(height(), 48.0);
    }

    #[test]
    fn a_disabled_switch_is_dim_in_either_position() {
        let t = dark();
        let state = State {
            enabled: false,
            ..State::IDLE
        };
        let mut ui = ui();
        draw(&mut ui, &t, AppMode::Studio, R, "Activo", true, state);
        assert!(uses(&ui, t.ink_dim) && !uses(&ui, t.accent));
    }

    #[test]
    fn the_text_stays_inside() {
        let (mut ui, t) = (ui(), dark());
        draw(
            &mut ui,
            &t,
            AppMode::Studio,
            R,
            "Una etiqueta muy larga",
            false,
            State {
                focused: true,
                ..State::IDLE
            },
        );
        assert!(!leaves(&ui, R));
    }
}
