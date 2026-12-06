//! Taking a screenshot from the window's side: the settings decide what, where
//! and how; the overlay (which needs the screen and the interface engine) is
//! run here, and what came of it is told to the application.

use crate::os;
use luminifex_domain::events::AppEvent;
use luminifex_domain::select::Mode;

use super::*;

impl Shell {
    /// Starts a screenshot in `mode`. The selection runs its own short loop
    /// over the whole screen, so the window waits until it is done.
    pub(super) fn start_capture(&mut self, mode: Mode) {
        let settings = self.core.capture_settings().clone();
        let folder = os::screenshots_folder().unwrap_or_else(|| std::path::PathBuf::from("."));
        let (date, time) = os::local_time();
        let job = settings.job(mode, &folder, date, time);
        let lang = self.core.ui_lang();
        match os::take_screenshot(&job, lang) {
            Ok(done) if done == luminifex_core::snap_service::CANCELLED => {}
            Ok(done) => {
                luminifex_domain::log_info!("screenshot: {done}");
                self.core.screenshot_taken(job.out.clone(), job.copy);
            }
            Err(e) => {
                luminifex_domain::log_error!("screenshot: {e}");
                self.core.report(AppEvent::ScreenshotFailed);
            }
        }
        self.needs_redraw = true;
    }

    /// Shows the window (it may be hidden in the tray) and brings it forward.
    pub(super) fn show_window(&mut self) {
        if let Some(window) = &self.window {
            window.set_visible(true);
            window.set_minimized(false);
            window.focus_window();
        }
        self.hidden = false;
        self.core.set_window_hidden(false);
        self.needs_redraw = true;
    }

    /// Hides the window and leaves Luminifex in the tray.
    pub(super) fn hide_window(&mut self) {
        if let Some(window) = &self.window {
            window.set_visible(false);
        }
        self.hidden = true;
        self.core.set_window_hidden(true);
    }
}
