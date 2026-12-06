//! The Creator's camera: its limits, what there is to say about it and the
//! vertical guide drawn over its picture. Its sound is never used.

use std::sync::Arc;

use crate::frame::FrameSlot;

/// Video bitrate of `camara.mp4`, in megabits per second.
pub const CAMERA_MBPS: u32 = 20;
/// The most the camera may be said to arrive late or early, in milliseconds.
pub const MAX_DELAY_MS: i32 = 500;
/// How much one step moves the delay, in milliseconds.
pub const DELAY_STEP_MS: i32 = 10;

/// The delay after moving it `steps` steps, within the allowed range.
pub fn step_delay(ms: i32, steps: i32) -> i32 {
    ms.saturating_add(steps.saturating_mul(DELAY_STEP_MS))
        .clamp(-MAX_DELAY_MS, MAX_DELAY_MS)
}

/// Where the chosen camera stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CameraState {
    /// None is chosen.
    #[default]
    None,
    /// The chosen one is not plugged in.
    Absent,
    /// Another source has the device.
    Busy,
    /// Opening.
    Starting,
    /// Giving picture.
    Live,
    /// Open, but the picture was lost.
    NoSignal,
}

/// What the interface shows about the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CameraView {
    pub state: CameraState,
    /// Its position in the list of video devices.
    pub device: Option<usize>,
    /// Whether its small view is wanted.
    pub show: bool,
    /// How late it arrives compared to the game.
    pub delay_ms: i32,
}

impl CameraView {
    pub fn chosen(&self) -> bool {
        self.state != CameraState::None
    }
}

/// What a take needs to record the camera.
#[derive(Clone)]
pub struct CameraFeed {
    pub slot: Arc<FrameSlot>,
    pub fps: u32,
    pub bitrate_mbps: u32,
}

impl CameraFeed {
    /// Whether it asks for the same thing: the same slot at the same rate and
    /// quality.
    pub fn same_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.slot, &other.slot)
            && (self.fps, self.bitrate_mbps) == (other.fps, other.bitrate_mbps)
    }
}

/// Where the 9:16 box falls on a picture `w` by `h`, centred and as tall as
/// it: its left edge and its width. A narrower picture is the whole box.
pub fn vertical_guide(w: f32, h: f32) -> (f32, f32) {
    let width = (h * 9.0 / 16.0).min(w);
    ((w - width) / 2.0, width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AppSettings;

    #[test]
    fn the_delay_moves_by_steps_and_stays_in_range() {
        assert_eq!(step_delay(0, 1), 10);
        assert_eq!(step_delay(0, -3), -30);
        assert_eq!(step_delay(495, 1), MAX_DELAY_MS);
        assert_eq!(step_delay(-500, -1), -MAX_DELAY_MS);
        assert_eq!(step_delay(120, 0), 120);
        assert_eq!(step_delay(0, i32::MAX), MAX_DELAY_MS);
    }

    #[test]
    fn the_vertical_guide_is_centred_and_never_wider_than_the_picture() {
        assert_eq!(vertical_guide(320.0, 180.0), (109.375, 101.25));
        assert_eq!(vertical_guide(1920.0, 1080.0), (656.25, 607.5));
        assert_eq!(vertical_guide(90.0, 320.0), (0.0, 90.0));
        assert_eq!(vertical_guide(0.0, 0.0), (0.0, 0.0));
    }

    #[test]
    fn the_camera_settings_are_kept_and_put_in_range() {
        let defaults = AppSettings::default();
        assert!(defaults.camera_device.is_none() && defaults.camera_view);
        assert_eq!(defaults.camera_delay_ms, 0);
        assert!(!defaults.to_json().unwrap().contains("cameraDevice"));

        let chosen = AppSettings {
            camera_device: Some("usb#camera".into()),
            camera_view: false,
            camera_delay_ms: 120,
            ..AppSettings::default()
        };
        assert_eq!(AppSettings::from_json(&chosen.to_json().unwrap()), chosen);
        let wild = AppSettings::from_json(r#"{"cameraDelayMs": 9000}"#);
        assert_eq!(wild.camera_delay_ms, MAX_DELAY_MS);
        let wild = AppSettings::from_json(r#"{"cameraDelayMs": -9000}"#);
        assert_eq!(wild.camera_delay_ms, -MAX_DELAY_MS);
    }
}
