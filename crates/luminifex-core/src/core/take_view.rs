//! What the model says about the take that is, or would be, recorded.

use luminifex_domain::take::{minutes_left, TakeView};

use super::*;
use crate::sources::AudioRoute;

impl Core {
    pub(super) fn take_view(&self) -> TakeView {
        let whole_pc = self.sources.source_kind.audio_route() == AudioRoute::System;
        TakeView {
            game_level: self.replay.game_level(),
            // The sound of the whole PC never goes into a clean recording.
            game_sound: !(self.view.clean_feed && whole_pc),
            minutes_left: self
                .replay
                .free_bytes()
                .map(|free| minutes_left(free, self.take_video_mbps())),
            troubles: self.take_watching.troubles,
        }
    }
}
