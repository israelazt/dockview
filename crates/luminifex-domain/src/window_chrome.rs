//! The frame of the window, which is ours (no system title bar): the header of
//! 4 rem with the four modes and the three window buttons, and what the
//! pointer is over at any point (the content, the header, a link, a button or a
//! resize edge). Plain arithmetic in physical pixels, so it is tested without a
//! window.

use crate::layout::Rect;

/// Height of the header in logical pixels (4 rem).
pub const HEADER_HEIGHT: f32 = 64.0;
/// Height of the right piece of the header, where the window buttons are
/// (3 rem).
pub const PIECE_HEIGHT: f32 = 48.0;
/// Width of each of the three window buttons in logical pixels (3 rem).
pub const BUTTON_WIDTH: f32 = 48.0;
/// Space between the window buttons in logical pixels (1 rem).
pub const BUTTON_GAP: f32 = 16.0;
/// Thickness of the strip along each edge that resizes the window, in logical
/// pixels.
pub const RESIZE_BAND: f32 = 6.0;
/// How far along an edge a corner reaches, in logical pixels (corners are
/// easier to grab than the thin band).
pub const CORNER_REACH: f32 = 14.0;
/// How many links the header has: one per mode.
pub const LINKS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowButton {
    Minimize,
    /// Maximizes, or restores a window that already is.
    Maximize,
    Close,
}

impl WindowButton {
    /// Left to right, as drawn.
    pub const ALL: [WindowButton; 3] = [Self::Minimize, Self::Maximize, Self::Close];
}

/// The edge or corner a resize drag starts from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// What is under a point of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// The rest of the window: the application itself.
    Content,
    /// The free part of the header: dragging it moves the window.
    Header,
    Button(WindowButton),
    Resize(Edge),
    /// A link to a mode, in the header: the interface answers there.
    Nav,
}

/// The shape the mouse cursor takes over a zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChromeCursor {
    /// The ordinary arrow (or whatever the content wants).
    Default,
    /// Up and down arrows (top and bottom edges).
    ResizeVertical,
    /// Left and right arrows (left and right edges).
    ResizeHorizontal,
    /// Along the line from top left to bottom right.
    ResizeNwSe,
    /// Along the line from top right to bottom left.
    ResizeNeSw,
}

impl Zone {
    /// The cursor to show over this zone.
    pub fn cursor(self) -> ChromeCursor {
        match self {
            Zone::Resize(Edge::Top | Edge::Bottom) => ChromeCursor::ResizeVertical,
            Zone::Resize(Edge::Left | Edge::Right) => ChromeCursor::ResizeHorizontal,
            Zone::Resize(Edge::TopLeft | Edge::BottomRight) => ChromeCursor::ResizeNwSe,
            Zone::Resize(Edge::TopRight | Edge::BottomLeft) => ChromeCursor::ResizeNeSw,
            _ => ChromeCursor::Default,
        }
    }
}

/// The window as it is now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chrome {
    /// Physical pixels.
    pub size: (u32, u32),
    /// Interface scale (physical pixels per logical pixel).
    pub scale: f32,
    pub maximized: bool,
    /// Full screen shows only the content: no header and no resize edges.
    pub fullscreen: bool,
    /// Where the links of the header were drawn last (physical pixels): the
    /// interface knows, because it measures the texts.
    pub links: [Rect; LINKS],
}

/// No link anywhere: before the first frame.
pub const NO_LINKS: [Rect; LINKS] = [Rect {
    x: 0.0,
    y: 0.0,
    w: 0.0,
    h: 0.0,
}; LINKS];

impl Chrome {
    fn px(&self, logical: f32) -> f32 {
        (logical * self.scale.max(0.1)).round()
    }

    /// Height of the header in physical pixels (0 in full screen).
    pub fn header_height(&self) -> f32 {
        if self.fullscreen {
            0.0
        } else {
            self.px(HEADER_HEIGHT)
        }
    }

    /// The header, or `None` in full screen.
    pub fn header(&self) -> Option<Rect> {
        (!self.fullscreen).then(|| Rect {
            x: 0.0,
            y: 0.0,
            w: self.size.0 as f32,
            h: self.header_height(),
        })
    }

    /// Everything under the header: where the application draws when it does
    /// not go under the header too.
    pub fn content(&self) -> Rect {
        let top = self.header_height();
        Rect {
            x: 0.0,
            y: top,
            w: self.size.0 as f32,
            h: (self.size.1 as f32 - top).max(0.0),
        }
    }

    /// Where `button` is, or `None` in full screen.
    pub fn button(&self, button: WindowButton) -> Option<Rect> {
        if self.fullscreen {
            return None;
        }
        let (width, gap) = (self.px(BUTTON_WIDTH), self.px(BUTTON_GAP));
        let slot = match button {
            WindowButton::Minimize => 2.0,
            WindowButton::Maximize => 1.0,
            WindowButton::Close => 0.0,
        };
        Some(Rect {
            x: self.size.0 as f32 - width * (slot + 1.0) - gap * slot,
            y: 0.0,
            w: width,
            h: self.px(PIECE_HEIGHT),
        })
    }

    /// Whether the window can be resized from its edges.
    pub fn resizable(&self) -> bool {
        !self.maximized && !self.fullscreen
    }

    /// What is under the physical point `(x, y)`. Resize edges win over the
    /// header, so the top edge of the window can be grabbed.
    pub fn zone_at(&self, x: f32, y: f32) -> Zone {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        if x < 0.0 || y < 0.0 || x >= w || y >= h {
            return Zone::Content;
        }
        if self.resizable() {
            if let Some(edge) = self.edge_at(x, y) {
                return Zone::Resize(edge);
            }
        }
        if y < self.header_height() {
            for button in WindowButton::ALL {
                if self.button(button).is_some_and(|r| r.contains(x, y)) {
                    return Zone::Button(button);
                }
            }
            if self.links.iter().any(|r| r.contains(x, y)) {
                return Zone::Nav;
            }
            return Zone::Header;
        }
        Zone::Content
    }

    fn edge_at(&self, x: f32, y: f32) -> Option<Edge> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let (band, reach) = (self.px(RESIZE_BAND), self.px(CORNER_REACH));
        let left = x < band;
        let right = x >= w - band;
        let top = y < band;
        let bottom = y >= h - band;
        let near_left = x < reach;
        let near_right = x >= w - reach;
        let near_top = y < reach;
        let near_bottom = y >= h - reach;
        match (
            (left && near_top) || (top && near_left),
            (right && near_top) || (top && near_right),
            (left && near_bottom) || (bottom && near_left),
            (right && near_bottom) || (bottom && near_right),
        ) {
            (true, ..) => Some(Edge::TopLeft),
            (_, true, ..) => Some(Edge::TopRight),
            (_, _, true, _) => Some(Edge::BottomLeft),
            (.., true) => Some(Edge::BottomRight),
            _ if top => Some(Edge::Top),
            _ if bottom => Some(Edge::Bottom),
            _ if left => Some(Edge::Left),
            _ if right => Some(Edge::Right),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A header whose first link is at x 100..200 and the rest follow.
    fn links() -> [Rect; LINKS] {
        let mut out = NO_LINKS;
        for (i, r) in out.iter_mut().enumerate() {
            *r = Rect {
                x: 100.0 + 100.0 * i as f32,
                y: 0.0,
                w: 100.0,
                h: HEADER_HEIGHT,
            };
        }
        out
    }

    fn chrome() -> Chrome {
        Chrome {
            size: (1280, 720),
            scale: 1.0,
            maximized: false,
            fullscreen: false,
            links: links(),
        }
    }

    #[test]
    fn the_header_is_four_rem_high() {
        assert_eq!(chrome().header_height(), 64.0);
        assert_eq!(HEADER_HEIGHT, crate::design::rem(4.0));
        let hi = Chrome {
            scale: 2.0,
            ..chrome()
        };
        assert_eq!(hi.header_height(), 128.0);
        assert_eq!(hi.header().unwrap().h, 128.0);
        assert_eq!(hi.content().y, 128.0);
        assert_eq!(hi.content().h, 720.0 - 128.0);
    }

    #[test]
    fn the_buttons_sit_at_the_right_end_in_order_with_a_rem_between_them() {
        let c = chrome();
        let min = c.button(WindowButton::Minimize).unwrap();
        let max = c.button(WindowButton::Maximize).unwrap();
        let close = c.button(WindowButton::Close).unwrap();
        assert_eq!(close.x + close.w, 1280.0);
        assert_eq!(max.x + max.w + BUTTON_GAP, close.x);
        assert_eq!(min.x + min.w + BUTTON_GAP, max.x);
        assert_eq!((close.w, close.h), (48.0, 48.0));
    }

    #[test]
    fn the_free_part_of_the_header_drags_the_window() {
        let c = chrome();
        assert_eq!(c.zone_at(20.0, 30.0), Zone::Header, "before the links");
        assert_eq!(c.zone_at(700.0, 30.0), Zone::Header, "after the links");
        // Under the right piece, below its 3 rem, the header is free too.
        assert_eq!(c.zone_at(1250.0, 56.0), Zone::Header);
        assert_eq!(c.zone_at(600.0, 300.0), Zone::Content);
    }

    #[test]
    fn links_and_buttons_do_not_drag() {
        let c = chrome();
        assert_eq!(c.zone_at(150.0, 30.0), Zone::Nav);
        assert_eq!(c.zone_at(450.0, 30.0), Zone::Nav);
        assert_eq!(c.zone_at(1250.0, 20.0), Zone::Button(WindowButton::Close));
        assert_eq!(
            c.zone_at(1190.0, 20.0),
            Zone::Button(WindowButton::Maximize)
        );
        assert_eq!(
            c.zone_at(1130.0, 20.0),
            Zone::Button(WindowButton::Minimize)
        );
        // The gap between two buttons is free.
        assert_eq!(c.zone_at(1220.0, 20.0), Zone::Header);
    }

    #[test]
    fn the_edges_and_corners_resize_and_win_over_the_header() {
        let c = chrome();
        assert_eq!(c.zone_at(640.0, 2.0), Zone::Resize(Edge::Top));
        assert_eq!(c.zone_at(640.0, 717.0), Zone::Resize(Edge::Bottom));
        assert_eq!(c.zone_at(2.0, 300.0), Zone::Resize(Edge::Left));
        assert_eq!(c.zone_at(1277.0, 300.0), Zone::Resize(Edge::Right));
        assert_eq!(c.zone_at(2.0, 2.0), Zone::Resize(Edge::TopLeft));
        assert_eq!(c.zone_at(1277.0, 2.0), Zone::Resize(Edge::TopRight));
        assert_eq!(c.zone_at(2.0, 717.0), Zone::Resize(Edge::BottomLeft));
        assert_eq!(c.zone_at(1277.0, 717.0), Zone::Resize(Edge::BottomRight));
        // The corner reaches further along the edge than the band is thick.
        assert_eq!(c.zone_at(10.0, 2.0), Zone::Resize(Edge::TopLeft));
        assert_eq!(c.zone_at(2.0, 10.0), Zone::Resize(Edge::TopLeft));
        assert_eq!(c.zone_at(20.0, 2.0), Zone::Resize(Edge::Top));
        // Just inside the band, the header answers again.
        assert_eq!(c.zone_at(640.0, 7.0), Zone::Header);
        assert_eq!(c.zone_at(1250.0, 7.0), Zone::Button(WindowButton::Close));
    }

    #[test]
    fn the_band_scales_with_the_interface() {
        let hi = Chrome {
            scale: 2.0,
            ..chrome()
        };
        assert_eq!(hi.zone_at(640.0, 10.0), Zone::Resize(Edge::Top));
        assert_eq!(hi.zone_at(640.0, 13.0), Zone::Header);
    }

    #[test]
    fn a_maximized_window_has_no_resize_edges() {
        let c = Chrome {
            maximized: true,
            ..chrome()
        };
        assert!(!c.resizable());
        assert_eq!(c.zone_at(640.0, 1.0), Zone::Header);
        assert_eq!(c.zone_at(1.0, 300.0), Zone::Content);
        assert_eq!(c.zone_at(1279.0, 1.0), Zone::Button(WindowButton::Close));
    }

    #[test]
    fn full_screen_is_all_content() {
        let c = Chrome {
            fullscreen: true,
            ..chrome()
        };
        assert!(c.header().is_none());
        assert!(c.button(WindowButton::Close).is_none());
        assert_eq!(c.zone_at(640.0, 1.0), Zone::Content);
        assert_eq!(c.zone_at(1279.0, 1.0), Zone::Content);
        assert_eq!(c.zone_at(150.0, 30.0), Zone::Content);
        assert_eq!(c.content().x, 0.0);
        assert_eq!(c.content().y, 0.0);
        assert_eq!(c.content().h, 720.0);
    }

    #[test]
    fn each_edge_has_the_cursor_that_points_along_it() {
        assert_eq!(
            Zone::Resize(Edge::Top).cursor(),
            ChromeCursor::ResizeVertical
        );
        assert_eq!(
            Zone::Resize(Edge::Bottom).cursor(),
            ChromeCursor::ResizeVertical
        );
        assert_eq!(
            Zone::Resize(Edge::Left).cursor(),
            ChromeCursor::ResizeHorizontal
        );
        assert_eq!(
            Zone::Resize(Edge::TopLeft).cursor(),
            ChromeCursor::ResizeNwSe
        );
        assert_eq!(
            Zone::Resize(Edge::BottomRight).cursor(),
            ChromeCursor::ResizeNwSe
        );
        assert_eq!(
            Zone::Resize(Edge::TopRight).cursor(),
            ChromeCursor::ResizeNeSw
        );
        assert_eq!(
            Zone::Resize(Edge::BottomLeft).cursor(),
            ChromeCursor::ResizeNeSw
        );
        assert_eq!(Zone::Header.cursor(), ChromeCursor::Default);
        assert_eq!(
            Zone::Button(WindowButton::Close).cursor(),
            ChromeCursor::Default
        );
    }

    #[test]
    fn a_point_outside_the_window_is_content() {
        let c = chrome();
        assert_eq!(c.zone_at(-1.0, 5.0), Zone::Content);
        assert_eq!(c.zone_at(1280.0, 5.0), Zone::Content);
        assert_eq!(c.zone_at(5.0, 720.0), Zone::Content);
    }

    #[test]
    fn a_tiny_window_still_answers_without_panicking() {
        let c = Chrome {
            size: (60, 40),
            ..chrome()
        };
        let _ = c.zone_at(30.0, 20.0);
        assert!(c.content().h >= 0.0);
    }
}
