//! The measures the design repeats everywhere. Lengths in rem (1 rem = 16
//! logical pixels; the program multiplies by the Windows scale), strokes in
//! logical pixels. The colours are in `theme`. See `docs/ARENA_PLAN.md`, §5.2.

/// One rem, in logical pixels.
pub const REM: f32 = 16.0;

/// `n` rem in logical pixels.
pub const fn rem(n: f32) -> f32 {
    n * REM
}

/// Padding, margin and gap, in rem.
pub const SPACE: [f32; 5] = [0.5, 1.0, 2.0, 3.0, 4.0];
/// Large shifts, in rem.
pub const SHIFT: [f32; 2] = [6.0, 8.0];
/// Heights of a small, a medium and the main control, in rem.
pub const CONTROL_COMPACT: f32 = 3.0;
pub const CONTROL_MEDIUM: f32 = 4.0;
pub const CONTROL_MAIN: f32 = 6.0;
/// The sizes of text, in rem.
pub const TEXT: [f32; 6] = [1.0, 1.25, 1.5, 2.0, 3.0, 6.0];
/// Icons, in logical pixels.
pub const ICON: f32 = 24.0;
pub const ICON_LARGE: f32 = 32.0;
/// The status dot, in rem.
pub const DOT: f32 = 1.0;
/// Strokes, in logical pixels.
pub const BAR: f32 = 4.0;
pub const FOCUS: f32 = 4.0;
pub const EDIT_FRAME: f32 = 3.0;
pub const FIELD_BORDER: f32 = 2.0;
pub const LIFT: f32 = 4.0;
pub const NUDGE: f32 = 6.0;
/// Motion, in milliseconds.
pub const MOTION_SHOW_MS: u32 = 220;
pub const MOTION_HOVER_MS: u32 = 120;
/// Seconds without moving before the controls go.
pub const IDLE_HIDE_SECS: f32 = 3.0;
/// How long a short notice stays: in the Creator, and elsewhere.
pub const TOAST_CREATOR_SECS: f32 = 2.6;
pub const TOAST_SECS: f32 = 2.2;

/// Nothing is round in Arena. These go in the last block of the plan.
pub const RADIUS_CARD: f32 = 0.0;
pub const RADIUS_CONTROL: f32 = 0.0;
pub const RADIUS_CHIP: f32 = 0.0;

/// The smallest the window can be made: below it the frame (title bar, row,
/// rail, strip) and the Studio panel no longer leave a useful picture.
pub const MIN_WINDOW: (f32, f32) = (960.0, 540.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rem_is_sixteen_logical_pixels() {
        assert_eq!(rem(1.0), 16.0);
        assert_eq!(rem(4.0), 64.0);
        assert_eq!(rem(0.5), 8.0);
    }

    #[test]
    fn nothing_is_round() {
        assert_eq!((RADIUS_CARD, RADIUS_CONTROL, RADIUS_CHIP), (0.0, 0.0, 0.0));
    }

    #[test]
    fn the_minimum_window_fits_the_frame_and_the_panel_with_room_for_a_picture() {
        use crate::layout::PANEL_WIDTH;
        use crate::window_chrome::{NAV_HEIGHT, RAIL_WIDTH, STRIP_HEIGHT, TITLE_BAR_HEIGHT};
        let (w, h) = MIN_WINDOW;
        let picture_w = w - RAIL_WIDTH - PANEL_WIDTH;
        let picture_h = h - TITLE_BAR_HEIGHT - NAV_HEIGHT - STRIP_HEIGHT;
        assert!(picture_w >= 480.0, "{picture_w}");
        assert!(picture_h >= 360.0, "{picture_h}");
    }
}
