//! The type scale of the design: ten named styles and no others
//! (`docs/ARENA_PLAN.md`, §5.3). Sizes are rem × 16 logical pixels.
//!
//! The line height of 0.9 and the letter spacing of -0.01em of `DISPLAY` are
//! not supported by the text engine: it keeps its default (see the plan).

use luminifex_domain::design::rem;
use luminifex_domain::theme::Color;

use crate::text::Weight;
use crate::{TextStyle, Ui};

/// A text style and whether it is drawn in capitals.
#[derive(Debug, Clone, Copy)]
pub struct Type {
    pub style: TextStyle,
    pub upper: bool,
}

impl Type {
    const fn new(rem_size: f32, weight: Weight, upper: bool) -> Self {
        Self {
            style: TextStyle::new(rem(rem_size), weight),
            upper,
        }
    }

    /// The same style with fixed-width digits.
    pub const fn tabular(self) -> Self {
        Self {
            style: self.style.tabular(),
            ..self
        }
    }

    /// What is drawn for `s`: in capitals when the style says so.
    pub fn shown(&self, s: &str) -> String {
        if self.upper {
            s.to_uppercase()
        } else {
            s.to_owned()
        }
    }

    /// Size of `s` in logical pixels.
    pub fn measure(&self, ui: &mut Ui, s: &str) -> (f32, f32) {
        ui.measure(&self.shown(s), self.style)
    }

    /// Draws `s` with its top-left at `(x, y)`; returns its width.
    pub fn draw(&self, ui: &mut Ui, s: &str, x: f32, y: f32, color: Color) -> f32 {
        ui.text(&self.shown(s), x, y, self.style, color)
    }
}

/// The headline of Settings and "no signal".
pub const DISPLAY: Type = Type::new(6.0, Weight::ExtraBold, true);
/// The main action.
pub const PRIMARY: Type = Type::new(3.0, Weight::ExtraBold, true);
/// Section titles and big actions.
pub const SECTION: Type = Type::new(2.0, Weight::ExtraBold, true);
/// The short notice and the title of the fault notice.
pub const NOTICE: Type = Type::new(2.0, Weight::ExtraBold, false);
/// The line under the title of the fault notice.
pub const FAULT_LINE: Type = Type::new(1.25, Weight::SemiBold, false);
/// The name of the program.
pub const BRAND: Type = Type::new(1.5, Weight::ExtraBold, true);
/// Rows of Settings.
pub const ROW: Type = Type::new(1.5, Weight::SemiBold, false);
/// Names of scenes and layers.
pub const ROW_STRONG: Type = Type::new(1.5, Weight::Bold, false);
/// Text, controls and modes.
pub const BODY: Type = Type::new(1.25, Weight::SemiBold, false);
/// The mode that is on and the option that is chosen.
pub const BODY_ACTIVE: Type = Type::new(1.25, Weight::ExtraBold, false);
/// Secondary data.
pub const DATA: Type = Type::new(1.0, Weight::SemiBold, false);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sizes_are_the_scales_in_rem() {
        let sizes: Vec<f32> = [DISPLAY, PRIMARY, SECTION, BRAND, ROW, BODY, DATA]
            .iter()
            .map(|t| t.style.size / 16.0)
            .collect();
        assert_eq!(sizes, [6.0, 3.0, 2.0, 1.5, 1.5, 1.25, 1.0]);
        for t in [
            DISPLAY,
            PRIMARY,
            SECTION,
            NOTICE,
            BRAND,
            ROW,
            ROW_STRONG,
            BODY,
            BODY_ACTIVE,
            DATA,
        ] {
            assert!(luminifex_domain::design::TEXT.contains(&(t.style.size / 16.0)));
        }
    }

    #[test]
    fn only_the_loud_styles_are_in_capitals() {
        assert_eq!(PRIMARY.shown("Jugar y grabar"), "JUGAR Y GRABAR");
        assert_eq!(SECTION.shown("Escenas"), "ESCENAS");
        assert_eq!(NOTICE.shown("Clip guardado"), "Clip guardado");
        assert_eq!(BODY.shown("Foto"), "Foto");
    }

    #[test]
    fn the_active_option_is_heavier_than_the_inactive() {
        assert!(BODY_ACTIVE.style.weight == Weight::ExtraBold);
        assert!(BODY.style.weight == Weight::SemiBold);
        assert!(ROW_STRONG.style.weight == Weight::Bold);
    }
}
