//! Which pictures a recorder reads: what is shown, or the source alone.

use std::sync::Arc;

use crate::frame::{FrameSlot, FrameTap};

/// Where a recorder's pictures come from.
#[derive(Clone)]
pub enum FrameFeed {
    /// What the slot keeps to be shown: the output, scenes and all.
    Output(Arc<FrameSlot>),
    /// What the source gives the slot, wherever the slot sends it.
    Clean(Arc<FrameSlot>),
}

impl FrameFeed {
    /// Starts giving `tap` every frame of this feed.
    pub fn attach(&self, tap: Arc<FrameTap>) {
        self.set(Some(tap));
    }

    /// Stops giving frames to `tap`.
    pub fn detach(&self) {
        self.set(None);
    }

    fn set(&self, tap: Option<Arc<FrameTap>>) {
        match self {
            Self::Output(slot) => slot.set_tap(tap),
            Self::Clean(slot) => slot.set_clean_tap(tap),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::frame::{ColorInfo, Frame, PixelFormat};

    fn frame(timestamp: i64) -> Frame {
        Frame {
            width: 4,
            height: 2,
            stride: 4,
            format: PixelFormat::Nv12,
            color: ColorInfo::default(),
            data: vec![0; 12],
            timestamp,
            arrived: Instant::now(),
        }
    }

    /// A source slot that forwards to a scene's input, and the output slot.
    fn forwarding() -> (Arc<FrameSlot>, Arc<FrameSlot>) {
        let source = Arc::new(FrameSlot::new());
        let scene_input = Arc::new(FrameSlot::new());
        source.set_forward(Some(Arc::clone(&scene_input)));
        (source, scene_input)
    }

    #[test]
    fn a_clean_tap_sees_the_source_even_when_the_slot_forwards() {
        let (source, scene_input) = forwarding();
        let tap = Arc::new(FrameTap::new(4));
        FrameFeed::Clean(Arc::clone(&source)).attach(Arc::clone(&tap));
        source.publish(frame(1));
        assert_eq!(tap.pending(), 1);
        assert_eq!(scene_input.take_latest().map(|f| f.timestamp), Some(1));
    }

    #[test]
    fn a_clean_tap_does_not_see_what_the_compositor_draws() {
        let (source, _) = forwarding();
        let output = Arc::new(FrameSlot::new());
        let (clean, shown) = (Arc::new(FrameTap::new(4)), Arc::new(FrameTap::new(4)));
        FrameFeed::Clean(source).attach(Arc::clone(&clean));
        FrameFeed::Output(Arc::clone(&output)).attach(Arc::clone(&shown));
        output.publish(frame(1));
        assert_eq!((clean.pending(), shown.pending()), (0, 1));
    }

    #[test]
    fn a_detached_feed_gets_nothing() {
        let slot = Arc::new(FrameSlot::new());
        for feed in [
            FrameFeed::Output(Arc::clone(&slot)),
            FrameFeed::Clean(Arc::clone(&slot)),
        ] {
            let tap = Arc::new(FrameTap::new(4));
            feed.attach(Arc::clone(&tap));
            feed.detach();
            slot.publish(frame(1));
            assert_eq!(tap.pending(), 0);
        }
    }
}
