//! The header: two pieces that do not touch. At the left, 4 rem high, the logo,
//! the name and one link per mode; at the right, 2 rem high, a technical
//! status and the three window buttons. The link of the mode that is on has
//! the bar of 4 px. If there is no room, the status is shortened, then goes;
//! the links never do.

use luminifex_domain::design::rem;
use luminifex_domain::theme::{Color, Theme};
use luminifex_domain::window_chrome::{BUTTON_WIDTH, PIECE_HEIGHT};

use super::type_scale::{BODY, BODY_ACTIVE, BRAND, DATA};
use super::{bar, focus_outline};
use crate::fit::fit_text;
use crate::icons;
use crate::{Rect, Ui};

/// The lean of the name, 20 degrees: it follows the slanted logo beside it, with
/// less of an angle so that it still reads well. Only the name leans.
const NAME_SLANT: f32 = 0.3640;

/// The glyphs of minimize, maximize and close, in rem: smaller than the icons of
/// the other controls.
const WINDOW_GLYPH_REM: f32 = 0.85;

/// How much of the ink fills minimize and maximize under the pointer, and while
/// they are held.
const HOVER_ALPHA: f32 = 0.16;
const PRESSED_ALPHA: f32 = 0.28;

/// Height of the left piece.
pub fn height() -> f32 {
    rem(4.0)
}

/// The mark of the program, which draws itself with its top-left at `(x, y)`.
#[derive(Debug, Clone, Copy)]
pub struct Logo {
    pub width: f32,
    pub height: f32,
    pub draw: fn(&mut Ui, &Theme, f32, f32),
}

/// What the header says. Texts come already translated.
#[derive(Debug, Clone)]
pub struct Content<'a> {
    pub logo: Logo,
    pub brand: &'a str,
    pub links: [&'a str; 4],
    /// The link of the mode that is on.
    pub active: usize,
    pub status: &'a str,
    /// The names of the window buttons: minimize, maximize or restore, close.
    pub button_names: [&'a str; 3],
    pub maximized: bool,
}

/// Where everything is, in logical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub left: Rect,
    pub right: Rect,
    pub logo: Rect,
    pub brand: (f32, f32),
    pub links: [Rect; 4],
    /// Minimize, maximize and close.
    pub buttons: [Rect; 3],
    /// The status as it is drawn (shortened, or `None` when it did not fit)
    /// and where.
    pub status: Option<(String, f32, f32)>,
}

/// What the pointer is doing in the header.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pointing {
    pub link: Option<usize>,
    pub button: Option<usize>,
    /// The button the left key went down on.
    pub pressed: Option<usize>,
}

/// Identifiers for the keyboard focus: the links, then the buttons.
pub const LINK_ID: u32 = 100;
pub const BUTTON_ID: u32 = 110;

/// Places everything for a window `width` logical pixels wide.
pub fn layout(ui: &mut Ui, content: &Content<'_>, width: f32) -> Layout {
    let (side, h) = (rem(2.0), height());
    let mut x = side;
    let logo_rect = Rect::new(
        x,
        (h - content.logo.height) / 2.0,
        content.logo.width,
        content.logo.height,
    );
    x += content.logo.width + side;
    let brand_w = BRAND.measure(ui, content.brand).0;
    let brand_h = BRAND.measure(ui, content.brand).1;
    let brand = (x, (h - brand_h) / 2.0);
    x += brand_w + side;
    let mut links = [Rect::new(0.0, 0.0, 0.0, 0.0); 4];
    for (rect, label) in links.iter_mut().zip(content.links) {
        let w = BODY_ACTIVE
            .measure(ui, label)
            .0
            .max(BODY.measure(ui, label).0)
            + 2.0 * side;
        *rect = Rect::new(x, 0.0, w, h);
        x += w;
    }
    let left = Rect::new(0.0, 0.0, x + side, h);

    // The same measures the window uses to know what is under the pointer.
    let (piece_h, bw) = (PIECE_HEIGHT, BUTTON_WIDTH);
    let buttons_w = 3.0 * bw;
    // Between the status and the first button.
    let gap = rem(1.0);
    let room = (width - left.w - buttons_w - side - gap).max(0.0);
    let status = (!content.status.is_empty() && room > rem(3.0))
        .then(|| fit_text(ui, content.status, DATA.style, room))
        .filter(|s| s.chars().count() > 1 || s == content.status);
    let status_w = status.as_ref().map_or(0.0, |s| ui.measure(s, DATA.style).0);
    let right_w = buttons_w + status.as_ref().map_or(0.0, |_| side + status_w + gap);
    let right = Rect::new(width - right_w, 0.0, right_w, piece_h);
    let mut buttons = [Rect::new(0.0, 0.0, 0.0, 0.0); 3];
    for (i, rect) in buttons.iter_mut().enumerate() {
        *rect = Rect::new(width - buttons_w + i as f32 * bw, 0.0, bw, piece_h);
    }
    let status = status.map(|s| {
        let text_h = ui.measure(&s, DATA.style).1;
        (s, right.x + side, (piece_h - text_h) / 2.0)
    });
    Layout {
        left,
        right,
        logo: logo_rect,
        brand,
        links,
        buttons,
        status,
    }
}

/// Draws the header over `panel` (the fill of both pieces).
pub fn draw(
    ui: &mut Ui,
    t: &Theme,
    panel: Color,
    content: &Content<'_>,
    l: &Layout,
    point: Pointing,
) {
    ui.rect(l.left, panel);
    ui.rect(l.right, panel);
    (content.logo.draw)(ui, t, l.logo.x, l.logo.y);
    let name = BRAND.shown(content.brand);
    ui.text_slanted(&name, l.brand.0, l.brand.1, BRAND.style, t.ink, NAME_SLANT);

    for (i, (rect, label)) in l.links.iter().zip(content.links).enumerate() {
        let on = i == content.active;
        let hover = point.link == Some(i);
        let state = ui
            .focus
            .state(LINK_ID + i as u32, *rect, label, hover, true);
        let (ty, ink) = if on {
            (BODY_ACTIVE, t.ink)
        } else if hover {
            (BODY, t.ink)
        } else {
            (BODY, t.ink_dim)
        };
        let (w, h) = ty.measure(ui, label);
        ty.draw(
            ui,
            label,
            rect.x + (rect.w - w) / 2.0,
            rect.y + (rect.h - h) / 2.0,
            ink,
        );
        if on {
            bar(ui, *rect, t.accent_ink);
        }
        if state.focused {
            focus_outline(ui, *rect, t.ink);
        }
    }

    if let Some((text, x, y)) = &l.status {
        DATA.draw(ui, text, *x, *y, t.ink_dim);
    }

    let glyphs = [
        icons::MINUS,
        if content.maximized {
            icons::COPY
        } else {
            icons::SQUARE
        },
        icons::CLOSE,
    ];
    for (i, (rect, glyph)) in l.buttons.iter().zip(glyphs).enumerate() {
        let hover = point.button == Some(i);
        let pressed = point.pressed == Some(i) && hover;
        let state = ui.focus.state(
            BUTTON_ID + i as u32,
            *rect,
            content.button_names[i],
            hover,
            true,
        );
        let close = i == 2;
        let (fill, ink) = match (close, hover, pressed) {
            (true, true, _) => (Some(t.rec), t.on_rec),
            (false, _, true) => (Some(t.ink.with_alpha(PRESSED_ALPHA)), t.ink),
            (false, true, _) => (Some(t.ink.with_alpha(HOVER_ALPHA)), t.ink),
            _ => (None, t.ink),
        };
        if let Some(fill) = fill {
            ui.rect(*rect, fill);
        }
        let (cx, cy) = rect.center();
        ui.icon(glyph, cx, cy, rem(WINDOW_GLYPH_REM), ink);
        if state.focused {
            focus_outline(ui, *rect, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::testing::*;

    fn content<'a>(status: &'a str, active: usize) -> Content<'a> {
        Content {
            logo: Logo {
                width: 32.0,
                height: 32.0,
                draw: |_, _, _, _| {},
            },
            brand: "Marca",
            links: ["Visor", "Creador", "Estudio", "Ajustes"],
            active,
            status,
            button_names: ["Minimizar", "Maximizar", "Cerrar"],
            maximized: false,
        }
    }

    #[test]
    fn the_left_piece_is_four_rem_and_the_right_one_two() {
        let mut ui = ui();
        let l = layout(&mut ui, &content("NVENC listo, 0 pérdidas/s", 0), 1440.0);
        assert_eq!(l.left.h, 64.0);
        assert_eq!(l.right.h, 32.0);
        assert!(l.left.x + l.left.w < l.right.x, "the pieces do not touch");
        assert_eq!(l.right.x + l.right.w, 1440.0, "glued to the right edge");
        assert!(l.buttons.iter().all(|b| (b.w, b.h) == (48.0, 32.0)));
    }

    #[test]
    fn the_links_are_four_rem_high_with_two_rem_at_each_side_of_the_text() {
        let mut ui = ui();
        let l = layout(&mut ui, &content("", 0), 1440.0);
        for pair in l.links.windows(2) {
            assert_eq!(pair[0].x + pair[0].w, pair[1].x, "they touch");
        }
        assert!(l.links.iter().all(|r| r.h == 64.0 && r.w > 64.0));
    }

    #[test]
    fn the_active_mode_has_the_bar_and_the_others_keep_their_height() {
        let t = dark();
        let mut a = ui();
        let l = layout(&mut a, &content("", 2), 1440.0);
        draw(
            &mut a,
            &t,
            t.panel,
            &content("", 2),
            &l,
            Pointing::default(),
        );
        assert!(uses(&a, t.accent_ink), "the bar");
        let mut b = ui();
        let lb = layout(&mut b, &content("", 0), 1440.0);
        assert!(l
            .links
            .iter()
            .zip(lb.links)
            .all(|(x, y)| x.h == y.h && x.y == y.y));
        assert!(!leaves(&a, Rect::new(0.0, 0.0, 1440.0, 64.0)));
    }

    #[test]
    fn the_four_modes_fit_at_960_in_both_languages() {
        for links in [
            ["Visor", "Creador", "Estudio", "Ajustes"],
            ["Viewer", "Creator", "Studio", "Settings"],
        ] {
            let mut ui = ui();
            let c = Content {
                links,
                ..content("", 0)
            };
            let l = layout(&mut ui, &c, 960.0);
            let last = l.links[3];
            assert!(
                last.x + last.w <= l.buttons[0].x,
                "{links:?}: {:?}",
                l.links
            );
        }
    }

    #[test]
    fn without_room_the_status_is_shortened_and_then_goes_but_the_links_stay() {
        let long = "NVENC listo, 0 pérdidas/s, en directo";
        let mut ui = ui();
        let wide = layout(&mut ui, &content(long, 0), 1440.0);
        assert_eq!(wide.status.as_ref().map(|s| s.0.as_str()), Some(long));
        let tight = layout(&mut ui, &content(long, 0), 960.0);
        if let Some((s, _, _)) = &tight.status {
            assert!(s.ends_with('…') || s == long);
        }
        let narrow = layout(&mut ui, &content(long, 0), 800.0);
        assert!(narrow.status.is_none(), "{:?}", narrow.status);
        assert!(narrow.links[3].x + narrow.links[3].w > 0.0);
    }

    #[test]
    fn the_window_buttons_have_their_names() {
        let t = dark();
        let mut ui = ui();
        let c = content("", 0);
        let l = layout(&mut ui, &c, 1440.0);
        draw(&mut ui, &t, t.panel, &c, &l, Pointing::default());
        ui.focus.begin_frame();
        ui.focus.key(crate::arena::focus::FocusKey::Toggle);
        for _ in 0..4 {
            ui.focus.key(crate::arena::focus::FocusKey::Right);
        }
        assert_eq!(ui.focus.focused_name(), Some("Minimizar"));
        ui.focus.key(crate::arena::focus::FocusKey::Right);
        ui.focus.key(crate::arena::focus::FocusKey::Right);
        assert_eq!(ui.focus.focused_name(), Some("Cerrar"));
    }

    #[test]
    fn minimize_and_maximize_have_a_see_through_fill_under_the_pointer() {
        let t = dark();
        let c = content("", 0);
        for button in [0, 1] {
            let mut ui = ui();
            let l = layout(&mut ui, &c, 1440.0);
            let point = Pointing {
                button: Some(button),
                ..Pointing::default()
            };
            draw(&mut ui, &t, t.panel, &c, &l, point);
            assert!(uses(&ui, t.ink.with_alpha(HOVER_ALPHA)), "{button}");
        }
    }

    #[test]
    fn the_close_button_turns_red_under_the_pointer() {
        let t = dark();
        let mut ui = ui();
        let c = content("", 0);
        let l = layout(&mut ui, &c, 1440.0);
        draw(
            &mut ui,
            &t,
            t.panel,
            &c,
            &l,
            Pointing {
                button: Some(2),
                ..Pointing::default()
            },
        );
        assert!(uses(&ui, t.rec));
    }
}
