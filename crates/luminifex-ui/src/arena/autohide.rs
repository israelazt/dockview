//! The layer that hides: after 3 s without movement it slides out of the
//! window, towards its nearest edge, in 220 ms with the curve of the design
//! (no transparency). While hidden it takes no clicks and no focus. It stays
//! while a slider is dragged, while the keyboard focus is inside it, and
//! whenever the caller says so (the viewer with no signal).

use crate::motion::arena_curve;
use crate::Rect;

/// Seconds without movement before the layer goes.
pub const IDLE_SECS: f32 = 3.0;
/// How long it takes to go or to come back, in seconds.
pub const SLIDE_SECS: f32 = 0.22;

/// What keeps the layer on screen this frame, besides movement.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Keep {
    pub dragging: bool,
    pub focus_inside: bool,
    /// For example, the viewer with no signal.
    pub always: bool,
}

impl Keep {
    fn any(self) -> bool {
        self.dragging || self.focus_inside || self.always
    }
}

/// The state of one hiding layer. `away` is 0 when it is in place and 1 when
/// it is out of the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Autohide {
    idle: f32,
    away: f32,
}

impl Default for Autohide {
    fn default() -> Self {
        Self::new()
    }
}

impl Autohide {
    pub fn new() -> Self {
        Self {
            idle: 0.0,
            away: 0.0,
        }
    }

    /// Advances `dt` seconds. `moved` is whether the pointer moved or a key
    /// was pressed since the last frame.
    pub fn update(&mut self, dt: f32, moved: bool, keep: Keep, animations: bool) {
        if moved || keep.any() {
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        let hide = self.idle >= IDLE_SECS;
        let target = if hide { 1.0 } else { 0.0 };
        if !animations {
            self.away = target;
            return;
        }
        let step = dt / SLIDE_SECS;
        self.away = if target > self.away {
            (self.away + step).min(1.0)
        } else {
            (self.away - step).max(0.0)
        };
    }

    /// Whether it takes clicks and focus: not once it has begun to leave.
    pub fn takes_input(&self) -> bool {
        self.away <= 0.0
    }

    /// Whether anything of it is still inside the window.
    pub fn is_visible(&self) -> bool {
        self.away < 1.0
    }

    /// Whether it is moving, so the window keeps drawing frames.
    pub fn is_moving(&self) -> bool {
        self.away > 0.0 && self.away < 1.0
    }

    /// How far, in logical pixels, to displace `layer` now: it moves in a
    /// straight line towards the nearest edge of a window `window` big.
    pub fn offset(&self, layer: Rect, window: (f32, f32)) -> (f32, f32) {
        let eased = arena_curve(self.away);
        let (left, right) = (layer.x, window.0 - (layer.x + layer.w));
        let (top, bottom) = (layer.y, window.1 - (layer.y + layer.h));
        let nearest = left.min(right).min(top).min(bottom);
        let (dx, dy) = if nearest == top {
            (0.0, -(layer.y + layer.h))
        } else if nearest == bottom {
            (0.0, window.1 - layer.y)
        } else if nearest == left {
            (-(layer.x + layer.w), 0.0)
        } else {
            (window.0 - layer.x, 0.0)
        };
        (dx * eased, dy * eased)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: (f32, f32) = (1280.0, 720.0);

    fn run(h: &mut Autohide, secs: f32, moved: bool, keep: Keep, animations: bool) {
        let frames = (secs / 0.01).round() as u32;
        for _ in 0..frames {
            h.update(0.01, moved, keep, animations);
        }
    }

    #[test]
    fn controls_slide_out_after_3_s() {
        let mut h = Autohide::new();
        run(&mut h, 2.9, false, Keep::default(), true);
        assert!(h.takes_input() && !h.is_moving());
        run(&mut h, 0.2, false, Keep::default(), true);
        assert!(h.is_moving(), "it begins to go at 3 s");
        run(&mut h, 0.3, false, Keep::default(), true);
        assert!(!h.is_visible(), "gone 220 ms later");
    }

    #[test]
    fn movement_brings_them_back() {
        let mut h = Autohide::new();
        run(&mut h, 4.0, false, Keep::default(), true);
        assert!(!h.is_visible());
        run(&mut h, 0.3, true, Keep::default(), true);
        assert!(h.takes_input());
    }

    #[test]
    fn a_drag_keeps_them() {
        let mut h = Autohide::new();
        let keep = Keep {
            dragging: true,
            ..Keep::default()
        };
        run(&mut h, 10.0, false, keep, true);
        assert!(h.takes_input());
    }

    #[test]
    fn keyboard_focus_keeps_them() {
        let mut h = Autohide::new();
        let keep = Keep {
            focus_inside: true,
            ..Keep::default()
        };
        run(&mut h, 10.0, false, keep, true);
        assert!(h.takes_input());
    }

    #[test]
    fn the_viewer_without_signal_keeps_them() {
        let mut h = Autohide::new();
        let keep = Keep {
            always: true,
            ..Keep::default()
        };
        run(&mut h, 10.0, false, keep, true);
        assert!(h.takes_input());
    }

    #[test]
    fn hidden_controls_take_no_clicks_or_focus() {
        let mut h = Autohide::new();
        run(&mut h, 3.05, false, Keep::default(), true);
        assert!(h.is_moving());
        assert!(!h.takes_input(), "not even while it goes");
    }

    #[test]
    fn without_animations_they_go_at_once() {
        let mut h = Autohide::new();
        run(&mut h, 3.01, false, Keep::default(), false);
        assert!(!h.is_visible() && !h.is_moving());
        h.update(0.01, true, Keep::default(), false);
        assert!(h.takes_input(), "and come back at once");
    }

    #[test]
    fn it_leaves_towards_its_nearest_edge_and_ends_outside() {
        let mut h = Autohide::new();
        run(&mut h, 4.0, false, Keep::default(), true);
        let bottom = Rect::new(300.0, 600.0, 600.0, 64.0);
        let (dx, dy) = h.offset(bottom, WINDOW);
        assert_eq!(dx, 0.0);
        assert!(bottom.y + dy >= WINDOW.1, "below the window: {dy}");
        let top = Rect::new(300.0, 10.0, 600.0, 64.0);
        let (_, dy) = h.offset(top, WINDOW);
        assert!(top.y + top.h + dy <= 0.0);
        let left = Rect::new(0.0, 300.0, 100.0, 64.0);
        let (dx, _) = h.offset(left, WINDOW);
        assert!(left.x + left.w + dx <= 0.0);
        let right = Rect::new(1180.0, 300.0, 100.0, 64.0);
        let (dx, _) = h.offset(right, WINDOW);
        assert!(right.x + dx >= WINDOW.0);
    }

    #[test]
    fn in_place_it_does_not_move() {
        let h = Autohide::new();
        assert_eq!(
            h.offset(Rect::new(0.0, 600.0, 300.0, 64.0), WINDOW),
            (0.0, 0.0)
        );
    }
}
