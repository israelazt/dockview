//! The logo: a straight "L" in two rectangles, until there is a final one.

use luminifex_domain::theme::Theme;

use crate::{Rect, Ui};

/// The side of the box of the logo, in logical pixels.
pub const SIZE: f32 = 32.0;
/// The thickness of its strokes.
const STROKE: f32 = 8.0;

/// Draws the logo with its top-left at `(x, y)`.
pub fn draw(ui: &mut Ui, t: &Theme, x: f32, y: f32) {
    ui.rect(Rect::new(x, y, STROKE, SIZE), 0.0, t.accent);
    ui.rect(Rect::new(x, y + SIZE - STROKE, SIZE, STROKE), 0.0, t.accent);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    #[test]
    fn the_logo_is_a_32_px_box_of_the_accent() {
        let mut ui = ui();
        draw(&mut ui, &dark(), 10.0, 20.0);
        assert!(uses(&ui, dark().accent));
        assert!(!leaves(&ui, Rect::new(10.0, 20.0, SIZE, SIZE)));
        assert_eq!(ui.vertices().len(), 12, "two rectangles, six vertices each");
    }
}
