//! A switch with its text: one button 3 rem high, drawn by Fexarium Kit's
//! `Switch` in the colours of the theme. The texts come from the caller ("Sí/No",
//! "Activo/Apagado"…).

use fx_ui::arena::{State as KitState, Switch};
use luminifex_domain::design::{rem, CONTROL_COMPACT};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Theme;

use super::State;
use crate::kit::kit_theme;
use crate::{Rect, Ui};

/// The height of a switch.
pub fn height() -> f32 {
    rem(CONTROL_COMPACT)
}

pub fn draw(ui: &mut Ui, t: &Theme, mode: AppMode, r: Rect, label: &str, on: bool, state: State) {
    let theme = kit_theme(t, mode, ui.scale(), true);
    let area = ui.kit_rect(r);
    let state = KitState {
        hover: state.hover,
        focused: state.focused,
        enabled: state.enabled,
        ..KitState::IDLE
    };
    // The screens decide what a press does: the kit's target is not used here.
    let switch = Switch {
        name: label,
        label,
        on,
        recording: false,
        target: (),
    };
    ui.kit(&theme, |f, m, theme| switch.draw(f, m, theme, area, state));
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
