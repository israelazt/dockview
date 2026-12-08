//! The mark of Luminifex: a slanted "L" and three stripes. The points are those
//! of `fexarium-brand/logos/luminifex-logo-{dark,light}.svg`, in its own units.

use luminifex_domain::theme::Theme;

use crate::arena::header::Logo;
use crate::{Rect, Ui};

/// The size of the box of the logo, in logical pixels.
const HEIGHT: f32 = 32.0;
/// What the mark covers of the family's 176.6 x 100 box: the "L" leaves the rest
/// empty, and the name goes next to what is seen.
const WIDTH: f32 = HEIGHT * 146.8 / 100.0;

pub const LOGO: Logo = Logo {
    width: WIDTH,
    height: HEIGHT,
    draw,
};

/// How far an edge leans to the left for each unit it goes down.
const SLANT: f32 = 29.8 / 64.0;

/// A slanted band: from `top` to `bottom`, between `left` and `right` as they
/// are at `bottom`.
struct Band {
    top: f32,
    bottom: f32,
    left: f32,
    right: f32,
}

/// The upright and the foot of the "L".
const LETTER: [Band; 2] = [
    Band {
        top: 0.0,
        bottom: 64.0,
        left: 16.8,
        right: 56.8,
    },
    Band {
        top: 64.0,
        bottom: 100.0,
        left: 0.0,
        right: 85.0,
    },
];
const STRIPES: [Band; 3] = [
    Band {
        top: 64.0,
        bottom: 100.0,
        left: 90.0,
        right: 100.0,
    },
    Band {
        top: 64.0,
        bottom: 100.0,
        left: 105.0,
        right: 115.0,
    },
    Band {
        top: 64.0,
        bottom: 100.0,
        left: 120.0,
        right: 130.0,
    },
];

/// Draws the logo with its top-left at `(x, y)`.
fn draw(ui: &mut Ui, t: &Theme, x: f32, y: f32) {
    for band in &LETTER {
        fill(ui, band, x, y, t.ink);
    }
    for band in &STRIPES {
        fill(ui, band, x, y, t.accent_ink);
    }
}

/// The renderer only knows upright rectangles: a slanted band is one of them for
/// each row of pixels, whose sides it smooths.
fn fill(ui: &mut Ui, band: &Band, x: f32, y: f32, color: luminifex_domain::theme::Color) {
    let unit = HEIGHT / 100.0;
    let scale = ui.scale();
    let first = (band.top * unit * scale).round() as u32;
    let last = (band.bottom * unit * scale).round() as u32;
    for row in first..last {
        let middle = (row as f32 + 0.5) / scale / unit;
        let lean = (band.bottom - middle) * SLANT;
        ui.rect(
            Rect::new(
                x + (band.left + lean) * unit,
                y + row as f32 / scale,
                (band.right - band.left) * unit,
                1.0 / scale,
            ),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    #[test]
    fn the_logo_stays_in_its_box_with_the_two_colours_of_the_brand() {
        let mut ui = ui();
        draw(&mut ui, &dark(), 10.0, 20.0);
        assert!(uses(&ui, dark().ink));
        assert!(uses(&ui, dark().accent_ink));
        assert!(!leaves(&ui, Rect::new(10.0, 20.0, WIDTH, HEIGHT)));
    }
}
