//! The fault notice: a piece of the fault colour glued to the left edge,
//! 2 rem under the top of the room it is given, with the title of what failed
//! and a line saying what keeps working. It stays while the fault lasts, even
//! when the controls are hidden.

use luminifex_domain::design::rem;
use luminifex_domain::theme::Theme;

use super::type_scale::{FAULT_LINE, NOTICE};
use crate::fit::fit_text;
use crate::{Rect, Ui};

/// What the notice says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words<'a> {
    pub title: &'a str,
    pub line: &'a str,
    /// How many troubles there are besides the first.
    pub more: usize,
}

/// Where the notice goes and what it shows, in logical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub rect: Rect,
    pub title: String,
    pub line: String,
}

/// Places the notice with its top `rem(2)` under `top`, cutting the texts to
/// what the width of the window allows.
pub fn place(ui: &mut Ui, words: &Words<'_>, top: f32) -> Placed {
    let (screen_w, _) = ui.logical_size();
    let (padx, pady) = (rem(2.0), rem(1.0));
    let inner = (screen_w - 2.0 * padx).max(rem(4.0));
    let title = fit_text(ui, words.title, NOTICE.style, inner);
    let line = if words.more > 0 {
        format!("{} +{}", words.line, words.more)
    } else {
        words.line.to_owned()
    };
    let line = fit_text(ui, &line, FAULT_LINE.style, inner);
    let (title_w, title_h) = NOTICE.measure(ui, &title);
    let (line_w, line_h) = FAULT_LINE.measure(ui, &line);
    let rect = Rect::new(
        0.0,
        top + rem(2.0),
        title_w.max(line_w) + 2.0 * padx,
        title_h + line_h + 2.0 * pady,
    );
    Placed { rect, title, line }
}

/// Draws the notice. `top` is the bottom edge of the header, or 0 when the
/// header is hidden.
pub fn draw(ui: &mut Ui, theme: &Theme, words: &Words<'_>, top: f32) {
    let p = place(ui, words, top);
    ui.rect(p.rect, 0.0, theme.fault);
    let x = p.rect.x + rem(2.0);
    let h = NOTICE.measure(ui, &p.title).1;
    NOTICE.draw(ui, &p.title, x, p.rect.y + rem(1.0), theme.on_fault);
    FAULT_LINE.draw(ui, &p.line, x, p.rect.y + rem(1.0) + h, theme.on_fault);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    fn words() -> Words<'static> {
        Words {
            title: "Micrófono desconectado",
            line: "La consola y la cámara siguen grabando",
            more: 0,
        }
    }

    #[test]
    fn it_is_glued_to_the_left_and_two_rem_under_the_header() {
        let mut ui = ui();
        let p = place(&mut ui, &words(), 64.0);
        assert_eq!((p.rect.x, p.rect.y), (0.0, 96.0));
        let none = place(&mut ui, &words(), 0.0);
        assert_eq!(none.rect.y, 32.0, "with the header hidden");
    }

    #[test]
    fn it_uses_the_fault_colour_with_its_own_ink() {
        let t = dark();
        let mut ui = ui();
        draw(&mut ui, &t, &words(), 64.0);
        assert!(uses(&ui, t.fault) && uses(&ui, t.on_fault));
        assert!(!uses(&ui, t.rec), "never the recording red");
    }

    #[test]
    fn several_troubles_show_the_first_and_how_many_more() {
        let mut ui = ui();
        let p = place(&mut ui, &Words { more: 4, ..words() }, 64.0);
        assert!(p.line.ends_with(" +4"), "{}", p.line);
        let one = place(&mut ui, &words(), 64.0);
        assert!(!one.line.contains('+'));
    }

    #[test]
    fn it_never_leaves_a_narrow_window() {
        let mut ui = Ui::new();
        ui.begin((300, 400), 1.0);
        let p = place(&mut ui, &Words { more: 3, ..words() }, 64.0);
        assert!(p.rect.w <= 300.0, "{}", p.rect.w);
    }
}
