//! What a take is watched by while the buffer runs: how loud the game is and
//! how much room is left for it.

use std::path::Path;
use std::time::{Duration, Instant};

use super::mic::smooth_level;
use super::ReplayService;

/// How often the free space is asked for.
const SPACE_EVERY: Duration = Duration::from_secs(2);

#[derive(Debug, Default)]
pub(super) struct TakeWatch {
    game_level: f32,
    free_bytes: Option<u64>,
    space_checked: Option<Instant>,
}

impl ReplayService {
    /// The smoothed loudness of the game, 0.0 to 1.0.
    pub fn game_level(&self) -> f32 {
        self.watch.game_level
    }

    /// Free bytes where recordings go, while the buffer is on and it is known.
    pub fn free_bytes(&self) -> Option<u64> {
        self.watch.free_bytes
    }

    pub(super) fn watch_take(&mut self, folder: &Path, now: Instant, dt: f32) {
        let Some(tap) = self.audio_tap() else {
            self.watch = TakeWatch::default();
            return;
        };
        self.watch.game_level = smooth_level(self.watch.game_level, tap.take_peak(), dt);
        let due = self
            .watch
            .space_checked
            .is_none_or(|at| now.duration_since(at) >= SPACE_EVERY);
        if due {
            self.watch.space_checked = Some(now);
            self.watch.free_bytes = self.machine.disk_free_bytes(folder);
        }
    }
}
