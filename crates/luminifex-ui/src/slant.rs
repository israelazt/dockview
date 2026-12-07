//! Text that leans, for the one word that goes beside the logo.

use luminifex_domain::theme::Color;

use crate::{TextStyle, Ui};

impl Ui {
    /// Like [`Ui::text`], leaning to the right: `slant` is how far a point moves
    /// for each pixel it is above the middle of the line (below it, it moves
    /// left), so the text keeps its centre and its measured width.
    pub fn text_slanted(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        style: TextStyle,
        color: Color,
        slant: f32,
    ) {
        let height = self.measure(s, style).1;
        let middle = (y + self.offset.1 + self.inset_top + height / 2.0) * self.scale;
        let first = self.vertices.len();
        self.text(s, x, y, style, color);
        for vertex in &mut self.vertices[first..] {
            vertex.pos[0] += (middle - vertex.pos[1]) * slant;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::arena::testing::*;
    use crate::arena::type_scale::BRAND;

    #[test]
    fn a_slanted_text_moves_its_top_right_and_its_bottom_left() {
        let (mut straight, mut slanted) = (ui(), ui());
        straight.text("L", 10.0, 10.0, BRAND.style, dark().ink);
        slanted.text_slanted("L", 10.0, 10.0, BRAND.style, dark().ink, 0.2);
        let moved: Vec<f32> = straight
            .vertices()
            .iter()
            .zip(slanted.vertices())
            .map(|(a, b)| b.pos[0] - a.pos[0])
            .collect();
        // The first vertex is a top corner, the third a bottom one.
        assert!(moved[0] > 0.0 && moved[2] < 0.0, "{moved:?}");
    }
}
