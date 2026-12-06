//! The Creator's camera as a running source: a capture of its own, publishing
//! to a slot that is neither the main source's nor the output's. When it should
//! be open is `Core`'s to decide (R13); its sound is never opened.

use std::sync::Arc;
use std::time::Instant;

use luminifex_domain::frame::FrameSlot;
use luminifex_domain::ports::{CaptureHandle, SourceMachine};
use luminifex_domain::sources::{CaptureOptions, CaptureStatus};

use crate::sources::Reconnect;

/// The rate taken for a camera that has not said its own yet.
const DEFAULT_FPS: u32 = 30;

struct Running {
    capture: Box<dyn CaptureHandle>,
    link: String,
    reconnect: Reconnect,
}

#[derive(Default)]
pub struct CameraService {
    /// Where the camera publishes; the same one for as long as the program runs.
    slot: Arc<FrameSlot>,
    running: Option<Running>,
    /// The last camera that gave picture and its real rate, kept while it is
    /// closed or has no signal so that the buffer is not given another one.
    known: Option<(String, u32)>,
}

impl CameraService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn slot(&self) -> &Arc<FrameSlot> {
        &self.slot
    }

    /// Opens the card `link` as the camera, letting go of any other first.
    pub fn open(&mut self, machine: &dyn SourceMachine, link: &str) {
        self.close();
        let options = CaptureOptions {
            nv12: true,
            ..CaptureOptions::default()
        };
        self.running = Some(Running {
            capture: machine.start_capture(link.to_owned(), options, Arc::clone(&self.slot)),
            link: link.to_owned(),
            reconnect: Reconnect::new(),
        });
    }

    /// Releases the card, and then forgets its last picture.
    pub fn close(&mut self) {
        if self.running.take().is_some() {
            drop(self.slot.take_latest());
        }
    }

    /// Whether the camera has the card `link` open.
    pub fn holds(&self, link: &str) -> bool {
        self.running.as_ref().is_some_and(|r| r.link == link)
    }

    /// The card that is open, if one is.
    pub fn link(&self) -> Option<&str> {
        self.running.as_ref().map(|r| r.link.as_str())
    }

    pub fn status(&self) -> Option<CaptureStatus> {
        self.running.as_ref().map(|r| r.capture.status())
    }

    /// Notes the real rate of the camera, and opens it again after a pause if
    /// it dropped out.
    pub fn maintain(&mut self, now: Instant, machine: &dyn SourceMachine) {
        if let (Some(link), Some(fps)) = (self.link(), self.running_fps()) {
            self.known = Some((link.to_owned(), fps));
        }
        let Some(running) = self.running.as_mut() else {
            return;
        };
        let lost = matches!(
            running.capture.status(),
            CaptureStatus::Disconnected { .. } | CaptureStatus::Failed(_)
        );
        if running.reconnect.tick(lost, now) {
            let link = running.link.clone();
            self.open(machine, &link);
        }
    }

    /// The frames per second of the open camera, while it gives picture.
    fn running_fps(&self) -> Option<u32> {
        match self.status()? {
            CaptureStatus::Running { native, .. } => Some(native.fps),
            _ => None,
        }
    }

    /// The frames per second of the camera `link`: those of the mode in use,
    /// or else the last ones it gave.
    pub fn fps(&self, link: &str) -> u32 {
        let known = || {
            self.known
                .as_ref()
                .filter(|(known, _)| known == link)
                .map(|&(_, fps)| fps)
        };
        self.running_fps()
            .filter(|_| self.holds(link))
            .or_else(known)
            .unwrap_or(DEFAULT_FPS)
    }
}
