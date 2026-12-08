//! The layer that hides: after 3 s without movement it slides out of the
//! window. The behaviour is Fexarium Kit's `Autohide`; this gives it the
//! seconds and the logical pixels the screens work in.

use std::time::Duration;

use fx_ui::arena::autohide::Autohide as Kit;
pub use fx_ui::arena::autohide::Keep;
use fx_ui::draw::Rect as KitRect;

use crate::Rect;

/// The kit places layers in whole units: hundredths of a pixel keep the slide
/// as fine as it was.
const UNITS: f32 = 100.0;

/// The state of one hiding layer.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Autohide(Kit);

impl Autohide {
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances `dt` seconds. `moved` is whether the pointer moved or a key
    /// was pressed since the last frame.
    pub fn update(&mut self, dt: f32, moved: bool, keep: Keep, animations: bool) {
        let passed = Duration::try_from_secs_f32(dt).unwrap_or_default();
        self.0.update(passed, moved, keep, animations);
    }

    /// Whether it takes clicks and focus: not once it has begun to leave.
    pub fn takes_input(&self) -> bool {
        self.0.takes_input()
    }

    /// Whether anything of it is still inside the window.
    pub fn is_visible(&self) -> bool {
        self.0.is_visible()
    }

    /// Whether it is moving, so the window keeps drawing frames.
    pub fn is_moving(&self) -> bool {
        self.0.is_visible() && !self.0.takes_input()
    }

    /// How far, in logical pixels, to displace `layer` now in a window
    /// `window` big.
    pub fn offset(&self, layer: Rect, window: (f32, f32)) -> (f32, f32) {
        let units = |v: f32| (v * UNITS).round() as i32;
        let from = KitRect::new(
            units(layer.x),
            units(layer.y),
            units(layer.w),
            units(layer.h),
        );
        let to = self
            .0
            .place(from, KitRect::new(0, 0, units(window.0), units(window.1)));
        (
            (to.x - from.x) as f32 / UNITS,
            (to.y - from.y) as f32 / UNITS,
        )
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
    fn once_gone_they_stay_gone() {
        let mut h = Autohide::new();
        run(&mut h, 4.0, false, Keep::default(), true);
        for _ in 0..10 {
            h.update(0.016, false, Keep::default(), true);
            assert!(!h.is_visible() && !h.is_moving());
        }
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
