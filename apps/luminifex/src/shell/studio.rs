//! The Studio panel in the window: how the window is shared between the video
//! and the panel, in the two units the pieces speak. The sharing itself is
//! `luminifex_domain::layout::studio_layout` (physical pixels, for the
//! renderer); the interface works in logical pixels, so this converts.

use luminifex_domain::design::rem;
use luminifex_domain::layout::{studio_layout, Rect as PhysicalRect};
use luminifex_ui::studio::footer;
use luminifex_ui::Rect;

/// Space around the video and the panel while the Studio is open, in logical
/// pixels: both become cards with air around them (it grows with the opening).
pub const CARD_MARGIN: f32 = 16.0;
pub use luminifex_ui::canvas_bar::BAR_H;
/// What the footer takes under the cards of a window `width` wide: its rows,
/// the space under them and one margin of air above, in logical pixels.
pub fn footer_band(width: f32) -> f32 {
    rem(footer::EDGE) + footer::height(width) + CARD_MARGIN
}

/// The room the video and the panel have in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudioPlace {
    /// Where the video is fitted, in physical pixels (for the renderer).
    pub video: PhysicalRect,
    /// The room the panel has now, in logical pixels; `None` when it is closed.
    pub panel: Option<Rect>,
    /// The left column (scenes and sources), in logical pixels; `None` when
    /// the window is too narrow for it or the Studio is closed.
    pub side: Option<Rect>,
    /// What the panel measures when fully open, in logical pixels.
    pub full_width: f32,
    /// The transition bar under the video, in logical pixels; `None` when the
    /// Studio is closed.
    pub bar: Option<Rect>,
    /// What the left column measures when fully open, in logical pixels.
    pub side_full_width: f32,
    /// The width left for the video, in logical pixels: what the controls over
    /// it anchor to.
    pub video_width: f32,
    /// The video's rectangle in logical pixels (where its frame is drawn and
    /// where what floats over it is anchored).
    pub video_logical: Rect,
}

/// Shares a `window` (physical pixels) at interface `scale`, with the panel
/// `openness` open (0 to 1): the columns touch the edges of the window, the
/// video is one margin from each, and the transition bar is under it.
pub fn place(window: (u32, u32), scale: f32, openness: f32) -> StudioPlace {
    let scale = scale.max(0.1);
    let open = openness.clamp(0.0, 1.0);
    let layout = studio_layout(window, scale, openness);
    let full = studio_layout(window, scale, 1.0);
    let logical = |r: PhysicalRect| Rect::new(r.x / scale, r.y / scale, r.w / scale, r.h / scale);
    let m = (CARD_MARGIN * scale * open).round();
    let footer = (footer_band(window.0 as f32 / scale) * scale * open).round();
    // What the columns and the picture share in height.
    let column = |r: PhysicalRect| PhysicalRect {
        y: m,
        h: (r.h - m - footer).max(1.0),
        ..r
    };
    let (video, panel, side, bar) = match layout.panel {
        None => (layout.video, None, None, None),
        Some(p) => {
            let mut video = column(layout.video);
            video.x += m;
            video.w = (video.w - 2.0 * m).max(1.0);
            let bar_h = BAR_H * scale * open;
            let taken = (bar_h + m).min((video.h - 1.0).max(0.0));
            video.h -= taken;
            let bar = PhysicalRect {
                x: video.x,
                y: video.y + video.h + m,
                w: video.w,
                h: (taken - m).max(0.0),
            };
            (video, Some(column(p)), layout.side.map(column), Some(bar))
        }
    };
    let width = |c: Option<PhysicalRect>| c.map_or(0.0, |c| c.w / scale);
    StudioPlace {
        video,
        panel: panel.map(logical),
        side: side.map(logical),
        bar: bar.map(logical),
        side_full_width: width(full.side),
        full_width: width(full.panel),
        video_width: video.w / scale,
        video_logical: logical(video),
    }
}

/// The transition bar under the video, fading in with the Studio.
pub fn draw_bar(
    ui: &mut luminifex_ui::Ui,
    bar: &mut luminifex_ui::canvas_bar::CanvasBar,
    model: &luminifex_domain::view::Model,
    place: &StudioPlace,
    pointer: &luminifex_ui::input::Pointer,
    openness: f32,
) {
    match place.bar.filter(|a| a.h > 0.0) {
        Some(area) => {
            ui.set_opacity(openness.clamp(0.0, 1.0));
            bar.frame(ui, model, area, pointer);
            ui.set_opacity(1.0);
        }
        // Nothing is drawn, so nothing can be pointed at.
        None => bar.frame_hidden(),
    }
}

/// The background of the Studio everywhere but where the picture goes (the
/// renderer clears to black). `content` is the size of the area under the
/// header, in logical pixels, and `openness` how far the columns are out.
pub fn draw_card_frame(
    ui: &mut luminifex_ui::Ui,
    theme: &luminifex_domain::theme::Theme,
    place: &StudioPlace,
    content: (f32, f32),
    openness: f32,
) {
    if place.panel.is_none() || openness <= 0.0 {
        return;
    }
    ui.set_opacity(openness.clamp(0.0, 1.0));
    for r in luminifex_ui::around(
        Rect::new(0.0, 0.0, content.0, content.1),
        place.video_logical,
    ) {
        ui.rect(r, theme.bg);
    }
    ui.set_opacity(1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use luminifex_domain::layout::PANEL_WIDTH;

    #[test]
    fn closed_the_video_has_the_whole_window_and_there_is_no_panel() {
        let p = place((1920, 1080), 1.0, 0.0);
        assert_eq!((p.panel, p.side, p.bar), (None, None, None));
        assert_eq!((p.video.x, p.video.w, p.video.h), (0.0, 1920.0, 1080.0));
        assert_eq!(p.video_logical, Rect::new(0.0, 0.0, 1920.0, 1080.0));
    }

    #[test]
    fn the_columns_touch_the_edges_and_the_video_is_one_margin_from_each() {
        let p = place((1440, 746), 1.0, 1.0);
        let (side, panel) = (p.side.expect("open"), p.panel.expect("open"));
        let m = CARD_MARGIN;
        assert_eq!((side.x, side.y, side.w), (0.0, m, PANEL_WIDTH));
        assert_eq!(panel.x + panel.w, 1440.0);
        assert_eq!(side.h, 746.0 - m - footer_band(1440.0));
        assert_eq!(p.video_logical.x - (side.x + side.w), m);
        assert_eq!(panel.x - (p.video_logical.x + p.video_logical.w), m);
    }

    #[test]
    fn the_smallest_window_still_has_a_picture_of_480_by_270() {
        use luminifex_domain::design::MIN_WINDOW;
        use luminifex_domain::window_chrome::HEADER_HEIGHT;
        let under = (MIN_WINDOW.1 - HEADER_HEIGHT) as u32;
        let video = place((MIN_WINDOW.0 as u32, under), 1.0, 1.0).video_logical;
        assert!(video.w >= 480.0 && video.h >= 270.0, "{video:?}");
    }

    #[test]
    fn the_transition_bar_sits_under_the_video_one_margin_away_and_as_wide() {
        let p = place((1920, 1080), 1.0, 1.0);
        let (bar, v) = (p.bar.expect("open"), p.video_logical);
        assert_eq!((bar.x, bar.w, bar.h), (v.x, v.w, BAR_H));
        assert_eq!(bar.y - (v.y + v.h), CARD_MARGIN);
        let panel = p.panel.expect("open");
        assert_eq!(panel.y + panel.h, bar.y + bar.h);
    }

    #[test]
    fn at_a_higher_scale_the_columns_are_the_same_in_logical_pixels() {
        let p = place((2160, 1215), 1.5, 1.0);
        assert_eq!(p.full_width, PANEL_WIDTH);
        assert_eq!(p.side_full_width, PANEL_WIDTH);
        assert_eq!(p.video.x, (PANEL_WIDTH + CARD_MARGIN) * 1.5);
        assert_eq!(p.video_logical.x, PANEL_WIDTH + CARD_MARGIN);
    }

    #[test]
    fn a_very_short_window_keeps_some_video_above_the_bar() {
        let p = place((1100, 200), 1.0, 1.0);
        assert!(p.video.h >= 1.0, "{}", p.video.h);
        assert!(p.bar.expect("open").h >= 0.0);
    }

    #[test]
    fn a_weird_scale_does_not_divide_by_zero() {
        let p = place((1280, 720), 0.0, 1.0);
        assert!(p.video_width.is_finite() && p.full_width.is_finite());
    }
}
