//! Where the pieces of the viewer go: the main piece at the left and the
//! second one at the right, both 2 rem over the bottom edge. When they do not
//! fit in one row, the second sits on top of the first with 0.5 rem between.

use luminifex_domain::design::rem;

use crate::Rect;

/// Width of the main piece, in rem.
pub const MAIN_W: f32 = 36.0;
/// Height of the main piece, in rem.
pub const MAIN_H: f32 = 6.0;
/// Height of the second piece, in rem.
pub const SIDE_H: f32 = 4.0;
/// Space under the pieces and between them when they stack, in rem.
pub const EDGE: f32 = 2.0;
pub const STACK_GAP: f32 = 0.5;

/// The two rectangles for a window `window` logical pixels big and a second
/// piece `side_w` wide.
pub fn pieces(window: (f32, f32), side_w: f32) -> (Rect, Rect) {
    let main_w = rem(MAIN_W).min(window.0);
    let main = Rect::new(0.0, window.1 - rem(EDGE) - rem(MAIN_H), main_w, rem(MAIN_H));
    let side_w = side_w.min(window.0);
    let side = if main.w + side_w + rem(STACK_GAP) <= window.0 {
        Rect::new(
            window.0 - side_w,
            window.1 - rem(EDGE) - rem(SIDE_H),
            side_w,
            rem(SIDE_H),
        )
    } else {
        Rect::new(
            window.0 - side_w,
            main.y - rem(STACK_GAP) - rem(SIDE_H),
            side_w,
            rem(SIDE_H),
        )
    };
    (main, side)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_1440_they_share_the_row_glued_to_their_edges() {
        let (main, side) = pieces((1440.0, 810.0), 500.0);
        assert_eq!((main.x, main.w, main.h), (0.0, 576.0, 96.0));
        assert_eq!(main.y + main.h, 810.0 - 32.0);
        assert_eq!(side.x + side.w, 1440.0);
        assert_eq!(side.y + side.h, 810.0 - 32.0);
        assert!(main.x + main.w < side.x);
    }

    #[test]
    fn at_960_the_second_piece_rises_over_the_first() {
        let (main, side) = pieces((960.0, 540.0), 520.0);
        assert!(main.w + side.w > 960.0 - 8.0);
        assert_eq!(side.y + side.h + 8.0, main.y);
        assert!(side.x >= 0.0 && side.x + side.w <= 960.0);
    }

    #[test]
    fn they_never_overlap_nor_leave_the_window() {
        for w in [640.0, 960.0, 1280.0, 1920.0] {
            let (main, side) = pieces((w, 540.0), 520.0);
            let apart =
                main.x + main.w <= side.x || side.y + side.h <= main.y || side.x + side.w <= main.x;
            assert!(apart, "{w}");
            assert!(main.x >= 0.0 && side.x >= 0.0 && side.y >= 0.0, "{w}");
        }
    }
}
