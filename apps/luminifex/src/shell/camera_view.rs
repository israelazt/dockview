//! The camera's picture over the video: where it goes on the window and
//! handing its newest frame to the graphics.

use dockview_domain::frame::FrameSlot;
use dockview_domain::layout::Rect as PhysicalRect;
use dockview_domain::presenter::{PresentError, Presenter};
use dockview_ui::Rect;

/// `view` (logical pixels, from `origin`, the corner of the video's room) in
/// physical pixels of the window.
pub fn inset_rect(view: Rect, origin: (f32, f32), scale: f32) -> PhysicalRect {
    PhysicalRect {
        x: (origin.0 + view.x) * scale,
        y: (origin.1 + view.y) * scale,
        w: view.w * scale,
        h: view.h * scale,
    }
}

/// Puts the camera's picture in `area` with the newest frame of `slot`; with
/// `None` there is none, and nothing is uploaded.
pub fn show(
    presenter: &mut dyn Presenter,
    slot: &FrameSlot,
    area: Option<PhysicalRect>,
) -> Result<(), PresentError> {
    presenter.set_inset(area);
    if area.is_none() {
        return Ok(());
    }
    let Some(frame) = slot.take_latest() else {
        return Ok(());
    };
    let sent = presenter.upload_inset(&frame);
    slot.recycle(frame);
    sent
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_is_placed_in_window_pixels() {
        let view = Rect::new(100.0, 40.0, 320.0, 180.0);
        // Without a frame around the video, and with one.
        for (origin, scale, expected) in [
            ((0.0, 0.0), 1.0, (100.0, 40.0, 320.0, 180.0)),
            ((60.0, 100.0), 1.0, (160.0, 140.0, 320.0, 180.0)),
            ((0.0, 0.0), 1.5, (150.0, 60.0, 480.0, 270.0)),
            ((60.0, 100.0), 1.5, (240.0, 210.0, 480.0, 270.0)),
        ] {
            let r = inset_rect(view, origin, scale);
            assert_eq!((r.x, r.y, r.w, r.h), expected, "{origin:?} at {scale}");
        }
    }
}
