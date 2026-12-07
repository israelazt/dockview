//! How the window is shared between the video and the Studio side panel. Plain
//! arithmetic in physical pixels, so it is tested without a window.

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Width of each column of the Studio in logical pixels (18 rem).
pub const PANEL_WIDTH: f32 = 288.0;
/// A narrow window shrinks the columns down to this (14 rem), no further.
pub const COLUMN_MIN: f32 = 224.0;
/// What the columns try to leave for the picture and the air beside it.
const VIDEO_ROOM: f32 = 512.0;

/// Width of each column in a window `logical` pixels wide.
pub fn column_width(logical: f32) -> f32 {
    ((logical - VIDEO_ROOM) / 2.0).clamp(COLUMN_MIN, PANEL_WIDTH)
}

/// Where the video area, the panel and the left column go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudioLayout {
    /// The area the video is fitted into (the whole window when closed).
    pub video: Rect,
    /// The panel, on the right; `None` when it takes no room.
    pub panel: Option<Rect>,
    /// The column on the left, only in a wide window; `None` otherwise.
    pub side: Option<Rect>,
}

/// Shares a `window` (physical pixels) at interface `scale`: a column at each
/// side and the video between them. `openness` goes from 0 (closed) to 1
/// (fully open) so the opening can be animated.
pub fn studio_layout(window: (u32, u32), scale: f32, openness: f32) -> StudioLayout {
    let (ww, wh) = (window.0 as f32, window.1 as f32);
    let scale = scale.max(0.1);
    let full = (column_width(ww / scale) * scale).min(ww / 2.0);
    let width = (full * openness.clamp(0.0, 1.0)).round();
    if width < 1.0 {
        return StudioLayout {
            video: Rect {
                x: 0.0,
                y: 0.0,
                w: ww,
                h: wh,
            },
            panel: None,
            side: None,
        };
    }
    let column = |x| Rect {
        x,
        y: 0.0,
        w: width,
        h: wh,
    };
    StudioLayout {
        side: Some(column(0.0)),
        video: Rect {
            x: width,
            y: 0.0,
            w: (ww - 2.0 * width).max(0.0),
            h: wh,
        },
        panel: Some(column(ww - width)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_gives_the_whole_window_to_the_video() {
        let l = studio_layout((1920, 1080), 1.0, 0.0);
        assert_eq!((l.video.x, l.video.w, l.video.h), (0.0, 1920.0, 1080.0));
        assert_eq!((l.panel, l.side), (None, None));
    }

    #[test]
    fn open_there_is_a_column_at_each_side_of_the_video() {
        let l = studio_layout((1440, 810), 1.0, 1.0);
        let (side, panel) = (l.side.unwrap(), l.panel.unwrap());
        assert_eq!((side.x, side.w), (0.0, PANEL_WIDTH));
        assert_eq!((panel.x, panel.w), (1440.0 - PANEL_WIDTH, PANEL_WIDTH));
        assert_eq!(
            (l.video.x, l.video.w),
            (PANEL_WIDTH, 1440.0 - 2.0 * PANEL_WIDTH)
        );
    }

    #[test]
    fn a_narrow_window_shrinks_the_columns_and_keeps_both() {
        let l = studio_layout((960, 540), 1.0, 1.0);
        assert_eq!(l.side.unwrap().w, COLUMN_MIN);
        assert_eq!(l.panel.unwrap().w, COLUMN_MIN);
        assert_eq!(l.video.w, 512.0, "the picture keeps its room");
    }

    #[test]
    fn the_columns_follow_the_scale_and_the_opening() {
        let l = studio_layout((2880, 1620), 1.5, 1.0);
        assert_eq!(l.side.unwrap().w, PANEL_WIDTH * 1.5);
        let half = studio_layout((1920, 1080), 1.0, 0.5);
        assert_eq!(half.panel.unwrap().w, PANEL_WIDTH / 2.0);
    }

    #[test]
    fn an_empty_window_does_not_break() {
        let l = studio_layout((0, 0), 1.0, 1.0);
        assert_eq!(l.panel, None);
        assert_eq!(l.video.w, 0.0);
    }

    #[test]
    fn the_panel_contains_its_own_pixels_only() {
        let panel = studio_layout((1100, 1080), 1.0, 1.0).panel.unwrap();
        assert!(panel.contains(1100.0 - PANEL_WIDTH, 0.0));
        assert!(!panel.contains(1100.0 - PANEL_WIDTH - 1.0, 10.0));
        assert!(!panel.contains(1100.0, 10.0));
    }
}
