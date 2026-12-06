//! What a take being recorded is missing, and when that counts (D21).

use std::time::{Duration, Instant};

/// How long something has to be missing before it counts: opening a source
/// again or changing resolution says nothing.
const GRACE: Duration = Duration::from_secs(1);

/// Something a take is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeTrouble {
    /// The game gives no picture.
    Game,
    Mic,
    Camera,
    GameSound,
    /// The disk is running low.
    Disk,
}

impl TakeTrouble {
    /// All of them, the most important first.
    pub const ALL: [Self; 5] = [
        Self::Game,
        Self::Mic,
        Self::Camera,
        Self::GameSound,
        Self::Disk,
    ];

    fn position(self) -> usize {
        self as usize
    }
}

/// Which of them there are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TakeTroubles {
    pub game: bool,
    pub mic: bool,
    pub camera: bool,
    pub game_sound: bool,
    pub disk: bool,
}

impl TakeTroubles {
    pub fn has(&self, trouble: TakeTrouble) -> bool {
        match trouble {
            TakeTrouble::Game => self.game,
            TakeTrouble::Mic => self.mic,
            TakeTrouble::Camera => self.camera,
            TakeTrouble::GameSound => self.game_sound,
            TakeTrouble::Disk => self.disk,
        }
    }

    fn set(&mut self, trouble: TakeTrouble, there: bool) {
        let flag = match trouble {
            TakeTrouble::Game => &mut self.game,
            TakeTrouble::Mic => &mut self.mic,
            TakeTrouble::Camera => &mut self.camera,
            TakeTrouble::GameSound => &mut self.game_sound,
            TakeTrouble::Disk => &mut self.disk,
        };
        *flag = there;
    }

    /// The most important one.
    pub fn first(&self) -> Option<TakeTrouble> {
        TakeTrouble::ALL.into_iter().find(|&t| self.has(t))
    }

    pub fn count(&self) -> usize {
        TakeTrouble::ALL
            .into_iter()
            .filter(|&t| self.has(t))
            .count()
    }
}

/// Tells which of the troubles seen count.
#[derive(Debug, Default)]
pub struct TroubleWatch {
    /// Since when each one has been seen without a break.
    since: [Option<Instant>; TakeTrouble::ALL.len()],
}

impl TroubleWatch {
    /// Given what is missing at `now`, what counts: what has been missing for a
    /// second, and low disk space at once. What is no longer seen goes at once.
    pub fn update(&mut self, now: Instant, seen: TakeTroubles) -> TakeTroubles {
        let mut counted = TakeTroubles::default();
        for trouble in TakeTrouble::ALL {
            let since = &mut self.since[trouble.position()];
            if !seen.has(trouble) {
                *since = None;
                continue;
            }
            let lasted = now.saturating_duration_since(*since.get_or_insert(now));
            counted.set(trouble, trouble == TakeTrouble::Disk || lasted >= GRACE);
        }
        counted
    }

    /// Forgets what had been seen.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> TakeTroubles {
        TakeTroubles {
            game: true,
            ..TakeTroubles::default()
        }
    }

    fn after(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn a_trouble_counts_after_a_second_and_goes_at_once() {
        let start = Instant::now();
        let mut watch = TroubleWatch::default();
        assert!(!watch.update(start, game()).game);
        assert!(!watch.update(after(start, 999), game()).game);
        assert!(watch.update(after(start, 1000), game()).game);
        let gone = watch.update(after(start, 1001), TakeTroubles::default());
        assert_eq!(gone, TakeTroubles::default());
    }

    #[test]
    fn a_short_gap_says_nothing() {
        let start = Instant::now();
        let mut watch = TroubleWatch::default();
        watch.update(start, game());
        watch.update(after(start, 600), TakeTroubles::default());
        watch.update(after(start, 700), game());
        assert!(!watch.update(after(start, 1600), game()).game);
        watch.reset();
        assert!(!watch.update(after(start, 5000), game()).game);
    }

    #[test]
    fn low_disk_counts_at_once() {
        let mut watch = TroubleWatch::default();
        let disk = TakeTroubles {
            disk: true,
            ..TakeTroubles::default()
        };
        assert_eq!(watch.update(Instant::now(), disk), disk);
    }

    #[test]
    fn the_first_trouble_is_the_most_important() {
        let mut troubles = TakeTroubles::default();
        assert_eq!((troubles.first(), troubles.count()), (None, 0));
        for (n, trouble) in TakeTrouble::ALL.into_iter().rev().enumerate() {
            troubles.set(trouble, true);
            assert_eq!((troubles.first(), troubles.count()), (Some(trouble), n + 1));
        }
    }
}
