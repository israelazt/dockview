//! The microphone of the replay service: opening and closing it, bringing it
//! back when it goes away, and the meter.

use std::time::{Duration, Instant};

use luminifex_domain::audio_status::AudioStatus;
use luminifex_domain::events::AppEvent;

use super::ReplayService;

/// How fast the microphone meter falls, in levels per second.
pub(super) const METER_FALL_PER_SEC: f32 = 1.5;
/// The longest step the meter is smoothed over, in seconds.
pub(super) const METER_MAX_STEP: f32 = 0.2;

/// How long a lost microphone waits before the next try to open it again.
pub(super) const MIC_RETRY_EVERY: Duration = Duration::from_secs(3);

/// The meter rises at once and falls smoothly.
pub(super) fn smooth_level(previous: f32, raw: f32, dt_secs: f32) -> f32 {
    let dt = dt_secs.clamp(0.0, METER_MAX_STEP);
    raw.max(previous - dt * METER_FALL_PER_SEC).clamp(0.0, 1.0)
}

impl ReplayService {
    pub fn mic_on(&self) -> bool {
        self.mic.is_some()
    }

    /// Whether the microphone that is on went away and has not come back.
    pub fn mic_lost(&self) -> bool {
        self.mic_lost
    }

    /// The microphone's state, or `None` while it is off.
    pub fn mic_status(&self) -> Option<AudioStatus> {
        self.mic.as_ref().map(|m| m.status())
    }

    /// The smoothed loudness of the microphone, 0.0 to 1.0.
    pub fn mic_level(&self) -> f32 {
        self.mic_level
    }

    /// Drops the microphone and what is kept to bring it back.
    pub(super) fn forget_mic(&mut self) {
        self.mic = None;
        self.mic_device = None;
        self.mic_lost = false;
        self.mic_retry_at = None;
    }

    pub fn close_mic(&mut self) {
        self.forget_mic();
        if let Some(recorder) = &self.recorder {
            recorder.clear_mic();
        }
        self.mic_level = 0.0;
    }

    /// Opens the microphone (`None` is the Windows default input). It needs
    /// the buffer, which carries its audio; returns whether it could open.
    pub fn open_mic(&mut self, device: Option<String>) -> bool {
        let Some(recorder) = &self.recorder else {
            return false;
        };
        self.mic = Some(self.machine.open_mic(device.clone(), recorder.mic_tap()));
        self.mic_device = device;
        self.mic_lost = false;
        self.mic_retry_at = None;
        true
    }

    /// Watches the microphone: when it goes away (unplugged, driver reset) it
    /// says so once, then opens the same device again every few seconds until
    /// it answers, and says so once more when it does.
    pub(super) fn watch_mic(&mut self, now: Instant) {
        let Some(status) = self.mic_status() else {
            return;
        };
        match status {
            AudioStatus::Running => {
                if self.mic_lost {
                    self.mic_lost = false;
                    luminifex_domain::log_info!("the microphone is back");
                    self.emit(AppEvent::MicBack);
                }
                self.mic_retry_at = None;
            }
            AudioStatus::Disconnected(_) | AudioStatus::Failed(_) => {
                if !self.mic_lost {
                    self.mic_lost = true;
                    luminifex_domain::log_warn!("the microphone went away: {status:?}");
                    self.emit(AppEvent::MicLost);
                }
                match self.mic_retry_at {
                    None => self.mic_retry_at = Some(now + self.mic_retry_every),
                    Some(at) if now >= at => {
                        self.mic_retry_at = Some(now + self.mic_retry_every);
                        if let Some(recorder) = &self.recorder {
                            let device = self.mic_device.clone();
                            self.mic = Some(self.machine.open_mic(device, recorder.mic_tap()));
                        }
                    }
                    Some(_) => {}
                }
            }
            AudioStatus::Starting | AudioStatus::Stopped => {}
        }
    }
}
