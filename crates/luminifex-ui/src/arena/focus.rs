//! The keyboard focus of the interface: Fexarium Kit's `FocusRing`, fed with
//! the logical rectangles of the screens. `F6` goes in and out; inside, the
//! arrows move, `Enter` and `Space` press, `Esc` leaves. **Outside the focus
//! every key does what it did before.**

pub use fx_ui::arena::FocusKey;
use fx_ui::arena::FocusRing as Kit;
use fx_ui::draw::Rect as KitRect;

use super::State;
use crate::Rect;

fn units(r: Rect) -> KitRect {
    KitRect::new(
        r.x.round() as i32,
        r.y.round() as i32,
        r.w.round() as i32,
        r.h.round() as i32,
    )
}

fn state_of(kit: fx_ui::arena::State) -> State {
    State {
        hover: kit.hover,
        focused: kit.focused,
        enabled: kit.enabled,
    }
}

/// Who can take the focus and who has it.
#[derive(Debug, Default)]
pub struct FocusRing(Kit);

impl FocusRing {
    /// Starts a frame: what was registered in the last one is what the keys use.
    pub fn begin_frame(&mut self) {
        self.0.begin_frame();
    }

    /// Registers a control in drawing order and says how it looks: the
    /// `State` has `focused` when it has the focus.
    pub fn state(&mut self, id: u32, rect: Rect, name: &str, hover: bool, enabled: bool) -> State {
        state_of(self.0.state(id, units(rect), name, hover, enabled))
    }

    /// Like [`FocusRing::state`], for a slider (left and right change its value).
    pub fn slider(&mut self, id: u32, rect: Rect, name: &str, hover: bool, enabled: bool) -> State {
        state_of(self.0.slider(id, units(rect), name, hover, enabled))
    }

    /// The focus is inside the interface (the hidden layers show).
    pub fn is_active(&self) -> bool {
        self.0.is_active()
    }

    /// The accessible name of what has the focus, for the tooltip.
    pub fn focused_name(&self) -> Option<&str> {
        self.0.focused_name()
    }

    /// Whether `id` was pressed with the keyboard since the last call.
    pub fn take_press(&mut self, id: u32) -> bool {
        self.0.take_press(id)
    }

    /// The steps `id` was asked to move (negative: down) since the last call.
    pub fn take_adjust(&mut self, id: u32) -> i32 {
        self.0.take_adjust(id)
    }

    /// Gives a key to the focus; `true` if the focus used it, so it does not
    /// go on to the shortcuts. Outside the focus, only `F6` is used.
    pub fn key(&mut self, key: FocusKey) -> bool {
        self.0.key(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ring that has drawn three buttons (ids 1, 2 and 3), the second a slider.
    fn drawn() -> FocusRing {
        let mut ring = FocusRing::default();
        for _ in 0..2 {
            ring.begin_frame();
            let r = |x| Rect::new(x, 0.0, 10.0, 10.0);
            ring.state(1, r(0.0), "Uno", false, true);
            ring.slider(2, r(20.0), "Dos", false, true);
            ring.state(3, r(40.0), "Tres", false, true);
        }
        ring
    }

    fn focused(ring: &mut FocusRing, id: u32) -> bool {
        ring.state(id, Rect::new(0.0, 0.0, 1.0, 1.0), "x", false, true)
            .focused
    }

    #[test]
    fn f6_enters_and_leaves() {
        let mut ring = drawn();
        assert!(!ring.is_active());
        assert!(ring.key(FocusKey::Toggle) && ring.is_active());
        assert!(ring.key(FocusKey::Toggle) && !ring.is_active());
    }

    #[test]
    fn arrows_move_in_drawing_order_and_wrap() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        assert_eq!(ring.focused_name(), Some("Uno"));
        ring.key(FocusKey::Down);
        assert_eq!(ring.focused_name(), Some("Dos"));
        ring.key(FocusKey::Down);
        assert_eq!(ring.focused_name(), Some("Tres"));
        ring.key(FocusKey::Right);
        assert_eq!(ring.focused_name(), Some("Uno"), "wraps round");
        ring.key(FocusKey::Up);
        assert_eq!(ring.focused_name(), Some("Tres"));
    }

    #[test]
    fn enter_and_space_press_the_focused_control() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Right);
        assert!(ring.key(FocusKey::Press));
        assert!(!ring.take_press(1));
        assert!(ring.take_press(2));
        assert!(!ring.take_press(2), "once");
    }

    #[test]
    fn escape_leaves_the_focus() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        assert!(ring.key(FocusKey::Escape));
        assert!(!ring.is_active());
    }

    #[test]
    fn keys_outside_the_focus_are_not_taken() {
        let mut ring = drawn();
        for key in [
            FocusKey::Left,
            FocusKey::Right,
            FocusKey::Up,
            FocusKey::Down,
            FocusKey::Press,
            FocusKey::Escape,
        ] {
            assert!(!ring.key(key), "{key:?}");
        }
        assert!(ring.focused_name().is_none());
    }

    #[test]
    fn a_focused_slider_takes_left_and_right() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Down);
        assert!(ring.key(FocusKey::Left));
        assert_eq!(ring.take_adjust(2), -1);
        ring.key(FocusKey::Right);
        assert_eq!(ring.take_adjust(2), 1);
        assert_eq!(ring.take_adjust(2), 0);
        assert_eq!(ring.focused_name(), Some("Dos"), "the focus did not move");
        // Up and down still move it.
        ring.key(FocusKey::Down);
        assert_eq!(ring.focused_name(), Some("Tres"));
    }

    #[test]
    fn a_control_that_goes_away_hands_the_focus_to_the_first() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Left);
        assert_eq!(ring.focused_name(), Some("Tres"));
        ring.begin_frame();
        ring.state(1, Rect::new(0.0, 0.0, 10.0, 10.0), "Uno", false, true);
        ring.begin_frame();
        assert_eq!(ring.focused_name(), Some("Uno"));
        assert!(focused(&mut ring, 1));
    }

    #[test]
    fn a_disabled_control_is_skipped_and_never_focused() {
        let mut ring = FocusRing::default();
        for _ in 0..2 {
            ring.begin_frame();
            ring.state(1, Rect::new(0.0, 0.0, 10.0, 10.0), "Uno", false, false);
            ring.state(2, Rect::new(20.0, 0.0, 10.0, 10.0), "Dos", false, true);
        }
        ring.key(FocusKey::Toggle);
        assert_eq!(ring.focused_name(), Some("Dos"));
    }
}
