//! The picture when there is none: the `bg` colour with vertical stripes of
//! 4 rem every 8 rem from edge to edge, a big title, what to do, and the name
//! of the card when it really is connected.

use luminifex_domain::design::rem;
use luminifex_domain::theme::Theme;

use crate::arena::type_scale::{BODY, DISPLAY, ROW};
use crate::{Rect, Ui};

/// The stripes that fit in `width`: each 4 rem wide, one every 8 rem.
pub fn stripes(width: f32) -> Vec<Rect> {
    let (w, every) = (rem(4.0), rem(8.0));
    let mut out = Vec::new();
    let mut x = 0.0;
    while x < width {
        out.push(Rect::new(x, 0.0, w.min(width - x), 1.0));
        x += every;
    }
    out
}

/// What the screen says.
#[derive(Debug, Clone, Copy)]
pub struct Words<'a> {
    pub title: &'a str,
    pub hint: &'a str,
    /// `Some` only when the card is really connected.
    pub connected: Option<&'a str>,
}

/// Draws it over `area`.
pub fn draw(ui: &mut Ui, t: &Theme, area: Rect, words: &Words<'_>) {
    ui.rect(area, 0.0, t.bg);
    for s in stripes(area.w) {
        ui.rect(Rect::new(area.x + s.x, area.y, s.w, area.h), 0.0, t.stripe);
    }
    let gap = rem(1.0);
    let lines = [(DISPLAY, words.title, t.ink), (ROW, words.hint, t.ink)];
    let mut heights: Vec<f32> = lines.iter().map(|(ty, s, _)| ty.measure(ui, s).1).collect();
    if let Some(name) = words.connected {
        heights.push(BODY.measure(ui, name).1);
    }
    let total: f32 = heights.iter().sum::<f32>() + gap * (heights.len() as f32 - 1.0);
    let mut y = area.y + (area.h - total) / 2.0;
    for (i, (ty, s, ink)) in lines.iter().enumerate() {
        let w = ty.measure(ui, s).0;
        ty.draw(ui, s, area.x + (area.w - w) / 2.0, y, *ink);
        y += heights[i] + gap;
    }
    if let Some(name) = words.connected {
        let w = BODY.measure(ui, name).0;
        BODY.draw(ui, name, area.x + (area.w - w) / 2.0, y, t.ink_dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    #[test]
    fn the_stripes_are_4_rem_wide_every_8_rem_edge_to_edge() {
        let s = stripes(1280.0);
        assert_eq!(s[0].x, 0.0);
        assert_eq!(s[0].w, 64.0);
        assert_eq!(s[1].x, 128.0);
        assert_eq!(s.len(), 10);
        assert_eq!(s.last().unwrap().x + s.last().unwrap().w, 1216.0);
    }

    #[test]
    fn connected_is_only_said_when_true() {
        let t = dark();
        let words = |connected| Words {
            title: "SIN SEÑAL",
            hint: "Revisa el cable",
            connected,
        };
        let mut a = ui();
        draw(&mut a, &t, Rect::new(0.0, 0.0, 1280.0, 720.0), &words(None));
        let mut b = ui();
        draw(
            &mut b,
            &t,
            Rect::new(0.0, 0.0, 1280.0, 720.0),
            &words(Some("UGREEN")),
        );
        assert!(b.vertices().len() > a.vertices().len());
    }

    #[test]
    fn it_uses_the_background_and_the_stripes() {
        let t = dark();
        let mut u = ui();
        draw(
            &mut u,
            &t,
            Rect::new(0.0, 0.0, 1280.0, 720.0),
            &Words {
                title: "X",
                hint: "Y",
                connected: None,
            },
        );
        assert!(uses(&u, t.bg) && uses(&u, t.stripe) && uses(&u, t.ink));
    }
}
