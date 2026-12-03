//! The camera's view: a second video in a small rectangle over the main one,
//! under the interface.

use super::*;

#[derive(Default)]
pub(super) struct Inset {
    video: Option<VideoTextures>,
    /// Where it goes; `None` shows none.
    area: Option<Rect>,
}

impl Renderer {
    /// Copies `frame` into GPU textures, to be the camera's picture.
    pub fn upload_inset(&mut self, frame: &Frame) -> Result<()> {
        let old = self.inset.video.take();
        self.inset.video = Some(self.filled(old, frame)?);
        Ok(())
    }

    /// Puts the camera's picture in `area` (physical pixels). `None` shows
    /// none and forgets the picture, so an old one never comes back.
    pub fn set_inset(&mut self, area: Option<Rect>) {
        if area.is_none() {
            self.inset.video = None;
        }
        self.inset.area = area;
    }

    /// Draws the camera's picture, fitted into its rectangle and scaled
    /// linearly whatever the preset.
    ///
    /// # Safety
    /// A render target must be bound on the context.
    pub(super) unsafe fn draw_inset(&self) {
        if let (Some(video), Some(area)) = (&self.inset.video, self.inset.area) {
            let fitted = letterbox_in(area, (video.width, video.height));
            // SAFETY: the caller bound a render target.
            unsafe { self.draw_video(video, fitted, Filter::Linear) };
        }
    }
}
