//! The keyboard focus of the interface.
//!
//! Every control that can take it registers itself in each frame, in drawing
//! order, with its rectangle and its accessible name. `F6` goes in and out of
//! the interface; inside, the arrows move from one to the next, `Enter` and
//! `Space` press, `Esc` leaves. Over a slider, left and right change its
//! value. **Outside the focus every key does what it did before**: this only
//! takes the keys while the focus is inside (and `F6` itself).

use super::State;
use crate::Rect;

/// What a control registers.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    id: u32,
    rect: Rect,
    name: String,
    slider: bool,
}

/// The keys the focus understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusKey {
    /// `F6`: in, or out.
    Toggle,
    Left,
    Right,
    Up,
    Down,
    /// `Enter` or `Space`.
    Press,
    Escape,
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Taken {
    /// The focus used the key: it does not go on to the shortcuts.
    pub taken: bool,
    /// The focus went in or out (the layers that hide must show or not).
    pub changed: bool,
}

const NOT_TAKEN: Taken = Taken {
    taken: false,
    changed: false,
};

/// The focus ring: who can take the focus and who has it.
#[derive(Debug, Default)]
pub struct FocusRing {
    /// The controls registered in the frame being drawn.
    entries: Vec<Entry>,
    /// The ones of the last frame drawn: what the keys move through.
    last: Vec<Entry>,
    /// The focus is inside the interface.
    active: bool,
    focused: Option<u32>,
    pressed: Option<u32>,
    adjust: Option<(u32, i32)>,
}

impl FocusRing {
    /// Starts a frame: what was registered in the last one is what the keys use.
    pub fn begin_frame(&mut self) {
        self.last = std::mem::take(&mut self.entries);
    }

    /// Registers a control in drawing order and says how it looks: the
    /// `State` has `focused` when it has the focus.
    pub fn state(&mut self, id: u32, rect: Rect, name: &str, hover: bool, enabled: bool) -> State {
        self.register(id, rect, name, false, hover, enabled)
    }

    /// Like [`FocusRing::state`], for a slider (left and right change its value).
    pub fn slider(&mut self, id: u32, rect: Rect, name: &str, hover: bool, enabled: bool) -> State {
        self.register(id, rect, name, true, hover, enabled)
    }

    fn register(
        &mut self,
        id: u32,
        rect: Rect,
        name: &str,
        slider: bool,
        hover: bool,
        enabled: bool,
    ) -> State {
        if enabled {
            self.entries.push(Entry {
                id,
                rect,
                name: name.to_owned(),
                slider,
            });
        }
        State {
            hover: hover && enabled,
            focused: self.active && enabled && self.current() == Some(id),
            enabled,
        }
        .effective()
    }

    /// The control that has the focus: the chosen one if it is still there,
    /// else the first.
    fn current(&self) -> Option<u32> {
        let list = if self.last.is_empty() {
            &self.entries
        } else {
            &self.last
        };
        self.focused
            .filter(|id| list.iter().any(|e| e.id == *id))
            .or_else(|| list.first().map(|e| e.id))
    }

    /// The focus is inside the interface (the hidden layers show).
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// The accessible name of what has the focus, for the tooltip.
    pub fn focused_name(&self) -> Option<&str> {
        let id = self.current().filter(|_| self.active)?;
        self.last
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.name.as_str())
    }

    /// The rectangle of what has the focus.
    pub fn focused_rect(&self) -> Option<Rect> {
        let id = self.current().filter(|_| self.active)?;
        self.last.iter().find(|e| e.id == id).map(|e| e.rect)
    }

    /// Whether `id` was pressed with the keyboard since the last call.
    pub fn take_press(&mut self, id: u32) -> bool {
        if self.pressed == Some(id) {
            self.pressed = None;
            return true;
        }
        false
    }

    /// The steps `id` was asked to move (negative: down) since the last call.
    pub fn take_adjust(&mut self, id: u32) -> i32 {
        match self.adjust {
            Some((who, steps)) if who == id => {
                self.adjust = None;
                steps
            }
            _ => 0,
        }
    }

    /// Gives a key to the focus. Outside it, only `F6` is taken.
    pub fn key(&mut self, key: FocusKey) -> Taken {
        if key == FocusKey::Toggle {
            self.active = !self.active;
            if self.active {
                self.focused = self.last.first().map(|e| e.id);
            }
            return Taken {
                taken: true,
                changed: true,
            };
        }
        if !self.active {
            return NOT_TAKEN;
        }
        let Some(now) = self.current() else {
            return NOT_TAKEN;
        };
        let on_slider = self.last.iter().any(|e| e.id == now && e.slider);
        let taken = Taken {
            taken: true,
            changed: false,
        };
        match key {
            FocusKey::Escape => {
                self.active = false;
                return Taken {
                    taken: true,
                    changed: true,
                };
            }
            FocusKey::Press => self.pressed = Some(now),
            FocusKey::Left if on_slider => self.adjust = Some((now, -1)),
            FocusKey::Right if on_slider => self.adjust = Some((now, 1)),
            FocusKey::Right | FocusKey::Down => self.move_by(now, 1),
            FocusKey::Left | FocusKey::Up => self.move_by(now, -1),
            FocusKey::Toggle => {}
        }
        taken
    }

    fn move_by(&mut self, now: u32, step: isize) {
        let at = self.last.iter().position(|e| e.id == now).unwrap_or(0) as isize;
        let n = self.last.len() as isize;
        self.focused = self
            .last
            .get((at + step).rem_euclid(n) as usize)
            .map(|e| e.id);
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
        assert!(ring.key(FocusKey::Toggle).changed && ring.is_active());
        assert!(ring.key(FocusKey::Toggle).changed && !ring.is_active());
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
        assert!(ring.key(FocusKey::Press).taken);
        assert!(!ring.take_press(1));
        assert!(ring.take_press(2));
        assert!(!ring.take_press(2), "once");
    }

    #[test]
    fn escape_leaves_the_focus() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        assert!(ring.key(FocusKey::Escape).taken);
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
            assert!(!ring.key(key).taken, "{key:?}");
        }
        assert!(ring.focused_name().is_none());
    }

    #[test]
    fn a_focused_slider_takes_left_and_right() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Down);
        assert!(ring.key(FocusKey::Left).taken);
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
