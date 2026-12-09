//! Where the Creator puts its three tiles and the footer, in logical pixels of
//! the room under the header. Pure arithmetic.

use luminifex_domain::design::rem;

use crate::Rect;

/// The side column, in rem.
pub const SIDE_COLUMN: f32 = 33.0;
/// Height of the info bar of a tile, and of the footer row, in rem.
pub const BAR: f32 = 6.0;
const MARGIN: f32 = 2.0;
const GAP: f32 = 1.0;
const PIECE_GAP: f32 = 0.5;
/// Below this width (in rem) the footer takes two rows.
pub const WIDE: f32 = 90.0;
/// Least height of a view, in rem, however short the window is.
const MIN_VIEW: f32 = 4.0;
/// The two buttons and the value of the clip's length, in rem.
const STEP: f32 = 2.5;
const STEP_VALUE: f32 = 3.0;
const STEP_HEIGHT: f32 = 3.0;
/// Half a screen: the margin at the sides, the bar under the game, the least
/// height of the row of camera and microphone, and the microphone's bar, in rem.
const HALF_MARGIN: f32 = 1.0;
const HALF_GAP: f32 = 0.75;
const HALF_CONSOLE_BAR: f32 = 3.0;
const HALF_ROW: f32 = 7.0;
const HALF_MIC_BAR: f32 = 4.25;

/// The «Save clip» piece: the button, then shorter, the length and longer.
pub fn save_parts(piece: Rect) -> [Rect; 4] {
    let (step, value, h) = (rem(STEP), rem(STEP_VALUE), rem(STEP_HEIGHT));
    let width = (2.0 * step + value).min(piece.w);
    let x = piece.x + piece.w - width;
    let y = piece.y + (piece.h - h) / 2.0;
    [
        Rect::new(piece.x, piece.y, piece.w - width, piece.h),
        Rect::new(x, y, step, h),
        Rect::new(x + step, y, value, h),
        Rect::new(x + step + value, y, step, h),
    ]
}

/// A tile: its picture (or list) and the bar under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub view: Rect,
    pub info: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub console: Tile,
    pub camera: Tile,
    /// The bars of the microphone's level, and its info bar.
    pub mic: Tile,
    /// Summary, save clip, just record, play and record.
    pub footer: [Rect; 4],
}

fn footer(w: f32, h: f32) -> ([Rect; 4], f32) {
    let m = rem(MARGIN);
    let (bar, gap) = (rem(BAR), rem(PIECE_GAP));
    // It touches both sides of the window.
    let inner = w;
    let widths = [rem(12.5), rem(26.0), rem(22.0), rem(28.0)];
    if w >= rem(WIDE) {
        let fixed = widths[1] + widths[2] + widths[3] + 3.0 * gap;
        let summary = (inner - fixed).max(widths[0]);
        let ws = [summary, widths[1], widths[2], widths[3]];
        let y = h - m - bar;
        let mut x = 0.0;
        let mut out = [Rect::new(0.0, 0.0, 0.0, 0.0); 4];
        for (r, wd) in out.iter_mut().zip(ws) {
            *r = Rect::new(x, y, wd, bar);
            x += wd + gap;
        }
        (out, y)
    } else {
        let y2 = h - m - bar;
        let y1 = y2 - gap - bar;
        let row = |a: f32, b: f32, y: f32| {
            let room = inner - gap;
            let wa = room * a / (a + b);
            (
                Rect::new(0.0, y, wa, bar),
                Rect::new(wa + gap, y, room - wa, bar),
            )
        };
        let (s, c) = row(widths[0], widths[1], y1);
        let (r, p) = row(widths[2], widths[3], y2);
        ([s, c, r, p], y1)
    }
}

/// Whether the room has the shape of half a screen: nearly as tall as wide, or
/// more, as when the window shares the screen with another program.
pub fn is_half(w: f32, h: f32) -> bool {
    w > 0.0 && h >= 0.9 * w
}

/// Half a screen: the game on top at its own shape and the full width, and the
/// camera and the microphone side by side under it.
fn half(w: f32, h: f32) -> Layout {
    let (m, gap) = (rem(HALF_MARGIN), rem(HALF_GAP));
    let (footer, footer_top) = footer(w, h);
    let (top, bottom) = (rem(GAP), footer_top - gap);
    let wide = w - 2.0 * m;
    let bar = rem(HALF_CONSOLE_BAR);
    let game_h = (wide * 9.0 / 16.0)
        .min(bottom - top - bar - gap - rem(HALF_ROW))
        .max(rem(MIN_VIEW));
    let console = Tile {
        view: Rect::new(m, top, wide, game_h),
        info: Rect::new(m, top + game_h, wide, bar),
    };
    let y = top + game_h + bar + gap;
    let row = (bottom - y).max(rem(MIN_VIEW));
    let each = (wide - gap) / 2.0;
    // The camera's picture beside its words, so it is large enough to frame.
    let picture = (row * 16.0 / 9.0).min(each / 2.0);
    let camera = Tile {
        view: Rect::new(m, y, picture, row),
        info: Rect::new(m + picture, y, each - picture, row),
    };
    let words = rem(HALF_MIC_BAR).min(row);
    let x = m + each + gap;
    let mic = Tile {
        info: Rect::new(x, y, each, words),
        view: Rect::new(x, y + words, each, row - words),
    };
    Layout {
        console,
        camera,
        mic,
        footer,
    }
}

/// The room is `w` by `h`; the footer sits at the bottom.
pub fn layout(w: f32, h: f32) -> Layout {
    if is_half(w, h) {
        return half(w, h);
    }
    let m = rem(MARGIN);
    let gap = rem(GAP);
    let (footer, footer_top) = footer(w, h);
    let top = rem(GAP);
    let bottom = (footer_top - gap).max(top + rem(10.0));
    let min_view = rem(MIN_VIEW);
    // The bars keep 6 rem unless the window is too short for them.
    let bar = rem(BAR).min(((bottom - top - gap - min_view) / 3.0).max(rem(2.0)));
    let side_w = rem(SIDE_COLUMN).min((w - 2.0 * m) / 2.0);
    let side_x = w - m - side_w;
    let main_w = (side_x - gap - m).max(rem(8.0));

    let console_view = Rect::new(m, top, main_w, (bottom - top - bar).max(min_view));
    let console = Tile {
        view: console_view,
        info: Rect::new(m, console_view.y + console_view.h, main_w, bar),
    };

    // The microphone: bars area and info bar at the bottom; the camera takes
    // what is left above.
    let mic_top = bottom - 2.0 * bar;
    let mic = Tile {
        view: Rect::new(side_x, mic_top, side_w, bar),
        info: Rect::new(side_x, mic_top + bar, side_w, bar),
    };
    let camera_view = Rect::new(
        side_x,
        top,
        side_w,
        (mic_top - gap - top - bar).max(min_view),
    );
    let camera = Tile {
        view: camera_view,
        info: Rect::new(side_x, camera_view.y + camera_view.h, side_w, bar),
    };
    Layout {
        console,
        camera,
        mic,
        footer,
    }
}

/// `inner` fitted in `view` with its aspect kept, centred.
pub fn fit(view: Rect, aspect: f32) -> Rect {
    let (mut w, mut h) = (view.w, view.w / aspect);
    if h > view.h {
        h = view.h;
        w = h * aspect;
    }
    Rect::new(
        view.x + (view.w - w) / 2.0,
        view.y + (view.h - h) / 2.0,
        w,
        h,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(r: Rect, w: f32, h: f32) -> bool {
        r.x >= -0.5 && r.y >= -0.5 && r.x + r.w <= w + 0.5 && r.y + r.h <= h + 0.5
    }

    fn all(l: &Layout) -> Vec<Rect> {
        let mut v = vec![
            l.console.view,
            l.console.info,
            l.camera.view,
            l.camera.info,
            l.mic.view,
            l.mic.info,
        ];
        v.extend(l.footer);
        v
    }

    fn apart(a: Rect, b: Rect) -> bool {
        a.x + a.w <= b.x + 0.5
            || b.x + b.w <= a.x + 0.5
            || a.y + a.h <= b.y + 0.5
            || b.y + b.h <= a.y + 0.5
    }

    #[test]
    fn the_tiles_keep_their_margins_at_1440_and_960() {
        for (w, h) in [(1440.0, 746.0), (960.0, 476.0)] {
            let l = layout(w, h);
            for r in all(&l) {
                assert!(inside(r, w, h), "{w}: {r:?}");
            }
            assert_eq!(l.console.view.x, 32.0);
            assert_eq!(l.camera.view.x + l.camera.view.w, w - 32.0);
            assert_eq!(l.footer[3].y + l.footer[3].h, h - 32.0);
            assert_eq!(l.footer[0].x, 0.0);
            assert_eq!(l.footer[3].x + l.footer[3].w, w);
        }
    }

    #[test]
    fn nothing_overlaps() {
        for (w, h) in [(1440.0, 746.0), (1100.0, 600.0), (960.0, 476.0)] {
            let r = all(&layout(w, h));
            for i in 0..r.len() {
                for j in i + 1..r.len() {
                    assert!(
                        apart(r[i], r[j]),
                        "{w}x{h}: {i} {:?} and {j} {:?}",
                        r[i],
                        r[j]
                    );
                }
            }
        }
    }

    #[test]
    fn the_side_column_is_33_rem_when_there_is_room() {
        let l = layout(1440.0, 800.0);
        assert_eq!(l.camera.view.w, 528.0);
        assert_eq!(l.mic.view.h, 96.0);
        assert_eq!(l.mic.info.h, 96.0);
        assert_eq!(l.console.info.h, 96.0);
    }

    #[test]
    fn the_footer_has_one_row_when_wide_and_two_when_narrow() {
        let wide = layout(1600.0, 800.0).footer;
        assert!(wide.iter().all(|r| r.y == wide[0].y));
        assert_eq!(wide[3].w, 448.0);
        assert_eq!(wide[2].w, 352.0);
        assert_eq!(wide[1].w, 416.0);
        let narrow = layout(960.0, 560.0).footer;
        assert_eq!(narrow[0].y, narrow[1].y);
        assert_eq!(narrow[2].y, narrow[3].y);
        assert!(narrow[2].y > narrow[0].y);
    }

    #[test]
    fn half_a_screen_shows_the_game_whole_over_camera_and_microphone() {
        for (w, h) in [(960.0, 966.0), (960.0, 880.0), (1280.0, 1326.0)] {
            assert!(is_half(w, h));
            let l = layout(w, h);
            let r = all(&l);
            for i in 0..r.len() {
                assert!(inside(r[i], w, h), "{w}x{h}: {:?}", r[i]);
                for j in i + 1..r.len() {
                    assert!(apart(r[i], r[j]), "{w}x{h}: {i} and {j}");
                }
            }
            assert_eq!(l.console.view.w, w - 32.0);
            assert!(l.console.view.h <= l.console.view.w * 9.0 / 16.0 + 0.5);
            assert_eq!(l.camera.view.y, l.mic.info.y);
            assert!(l.camera.view.h >= 111.0, "{w}x{h}: {:?}", l.camera.view);
        }
        let l = layout(960.0, 966.0);
        assert!((l.console.view.h - 522.0).abs() < 0.5);
        assert!(!is_half(1440.0, 746.0) && !is_half(960.0, 560.0));
    }

    #[test]
    fn the_preview_is_never_stretched() {
        let view = Rect::new(0.0, 0.0, 500.0, 500.0);
        let r = fit(view, 16.0 / 9.0);
        assert!((r.w / r.h - 16.0 / 9.0).abs() < 0.01);
        assert!(r.w <= 500.0 && r.h <= 500.0);
        let tall = fit(Rect::new(0.0, 0.0, 900.0, 200.0), 16.0 / 9.0);
        assert!(tall.h <= 200.0 && (tall.w / tall.h - 16.0 / 9.0).abs() < 0.01);
    }
}
