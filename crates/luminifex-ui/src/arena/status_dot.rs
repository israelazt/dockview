//! The dot of a state: a solid square of 1 rem. It never goes without a text
//! beside it: the colour alone tells nothing.

use luminifex_domain::design::{rem, DOT};
use luminifex_domain::theme::{Color, Theme};

use crate::{Rect, Ui};

/// What a dot says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dot {
    /// Ready, connected.
    Ready,
    /// Gone, disconnected.
    Off,
    /// Recording.
    Recording,
}

impl Dot {
    pub fn color(self, t: &Theme) -> Color {
        match self {
            Self::Ready => t.dot_ready,
            Self::Off => t.dot_off,
            Self::Recording => t.rec_dot,
        }
    }
}

/// Draws the dot with its top-left at `(x, y)`; returns its side.
pub fn draw(ui: &mut Ui, t: &Theme, dot: Dot, x: f32, y: f32) -> f32 {
    let side = rem(DOT);
    ui.rect(Rect::new(x, y, side, side), 0.0, dot.color(t));
    side
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    #[test]
    fn the_dot_is_a_one_rem_square_in_the_colour_of_its_state() {
        for dot in [Dot::Ready, Dot::Off, Dot::Recording] {
            let mut ui = ui();
            let side = draw(&mut ui, &dark(), dot, 0.0, 0.0);
            assert_eq!(side, 16.0);
            assert!(uses(&ui, dot.color(&dark())));
            assert!(!leaves(&ui, Rect::new(0.0, 0.0, 16.0, 16.0)));
        }
    }

    #[test]
    fn the_three_states_have_three_colours() {
        let t = dark();
        assert_ne!(Dot::Ready.color(&t), Dot::Off.color(&t));
        assert_ne!(Dot::Off.color(&t), Dot::Recording.color(&t));
    }
}
