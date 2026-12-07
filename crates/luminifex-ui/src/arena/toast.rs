//! The short notice: a piece centred 6 rem under the top edge, ink on the
//! colour of the text, with no animation and no transparency. A new one
//! replaces the old one; it takes no clicks and no focus.

use luminifex_domain::design::rem;
use luminifex_domain::theme::Theme;

use super::type_scale::NOTICE;
use crate::stats_data::wrap_text;
use crate::{Rect, Ui};

/// How long a notice stays in the Creator, in seconds.
pub const CREATOR_SECS: f32 = 2.6;
/// How long it stays in the other modes.
pub const OTHER_SECS: f32 = 2.2;

/// Kept so callers say what happened; the notice looks the same for all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
struct Toast {
    text: String,
    /// Seconds it lasts.
    life: f32,
    /// Seconds since it appeared.
    age: f32,
}

/// Holds the current notice, if any.
#[derive(Debug, Default)]
pub struct ToastHost {
    current: Option<Toast>,
}

/// How long a notice lasts when the base mode is the Creator or not.
pub fn lifetime(creator: bool) -> f32 {
    if creator {
        CREATOR_SECS
    } else {
        OTHER_SECS
    }
}

impl ToastHost {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows `text` for `life` seconds, in place of any notice on screen.
    pub fn show(&mut self, text: impl Into<String>, _kind: ToastKind, creator: bool) {
        self.current = Some(Toast {
            text: text.into(),
            life: lifetime(creator),
            age: 0.0,
        });
    }

    pub fn is_visible(&self) -> bool {
        self.current.is_some()
    }

    /// Advances time and draws the notice while it lives.
    pub fn frame(&mut self, ui: &mut Ui, theme: &Theme, dt: f32) {
        let Some(toast) = self.current.as_mut() else {
            return;
        };
        toast.age += dt;
        if toast.age >= toast.life {
            self.current = None;
            return;
        }
        let (screen_w, screen_h) = ui.logical_size();
        let (padx, pady) = (rem(2.0), rem(1.0));
        let max_inner = (screen_w - 2.0 * rem(2.0) - 2.0 * padx).max(rem(4.0));
        let lines = wrap_text(ui, &toast.text, NOTICE.style, max_inner);
        let line_h = NOTICE.measure(ui, "Ag").1;
        let text_w = lines
            .iter()
            .map(|l| NOTICE.measure(ui, l).0)
            .fold(0.0, f32::max);
        let w = (text_w + 2.0 * padx).min(screen_w);
        let h = (lines.len() as f32 * line_h + 2.0 * pady).max(rem(4.0));
        let y = rem(6.0).min((screen_h - h).max(0.0));
        let rect = Rect::new(((screen_w - w) / 2.0).round(), y, w.round(), h.round());
        ui.rect(rect, 0.0, theme.ink);
        let top = rect.y + (rect.h - lines.len() as f32 * line_h) / 2.0;
        for (i, line) in lines.iter().enumerate() {
            let lw = NOTICE.measure(ui, line).0;
            NOTICE.draw(
                ui,
                line,
                rect.x + (rect.w - lw) / 2.0,
                top + i as f32 * line_h,
                theme.bg,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ui() -> Ui {
        let mut ui = Ui::new();
        ui.begin((1280, 720), 1.0);
        ui
    }

    #[test]
    fn nothing_is_drawn_without_a_notice() {
        let mut host = ToastHost::new();
        let mut ui = ui();
        host.frame(&mut ui, &Theme::dark(), 0.016);
        assert!(ui.vertices().is_empty());
        assert!(!host.is_visible());
    }

    #[test]
    fn a_notice_lasts_2_6_s_in_the_creator_and_2_2_s_elsewhere() {
        for (creator, secs) in [(true, 2.6), (false, 2.2)] {
            let mut host = ToastHost::new();
            host.show("Clip saved", ToastKind::Success, creator);
            let mut ui = ui();
            host.frame(&mut ui, &Theme::dark(), secs - 0.1);
            assert!(host.is_visible(), "creator {creator}");
            host.frame(&mut ui, &Theme::dark(), 0.2);
            assert!(!host.is_visible(), "creator {creator}");
        }
    }

    #[test]
    fn a_new_notice_replaces_the_old_one() {
        let mut host = ToastHost::new();
        host.show("first", ToastKind::Info, false);
        let mut ui = ui();
        host.frame(&mut ui, &Theme::dark(), 2.0);
        host.show("second", ToastKind::Error, false);
        host.frame(&mut ui, &Theme::dark(), 1.0);
        assert!(host.is_visible(), "the clock restarted");
        assert_eq!(host.current.as_ref().unwrap().text, "second");
    }

    #[test]
    fn it_is_drawn_whole_with_no_transparency_and_takes_no_clicks() {
        let mut host = ToastHost::new();
        host.show("Clip saved", ToastKind::Success, true);
        let mut ui = ui();
        host.frame(&mut ui, &Theme::dark(), 0.0);
        assert!(ui.vertices().iter().all(|v| v.color[3] >= 0.99));
        // It never registers with the keyboard focus.
        assert!(!ui.focus.is_active());
    }

    #[test]
    fn it_sits_6_rem_under_the_top_and_is_centred() {
        let mut host = ToastHost::new();
        host.show("Clip saved", ToastKind::Success, false);
        let mut ui = ui();
        host.frame(&mut ui, &Theme::light(), 0.0);
        let ys: Vec<f32> = ui.vertices().iter().map(|v| v.pos[1]).collect();
        assert!((ys.iter().cloned().fold(f32::MAX, f32::min) - 96.0).abs() < 3.0);
        let xs: Vec<f32> = ui.vertices().iter().map(|v| v.pos[0]).collect();
        let (min, max) = (
            xs.iter().cloned().fold(f32::MAX, f32::min),
            xs.iter().cloned().fold(f32::MIN, f32::max),
        );
        assert!(((min + max) / 2.0 - 640.0).abs() < 4.0);
    }

    #[test]
    fn a_long_notice_wraps_and_never_leaves_the_window() {
        let mut host = ToastHost::new();
        let long = "Windows keeps Print Screen: turn off the option in Accessibility, then Keyboard, and try again";
        host.show(long, ToastKind::Error, true);
        let mut ui = Ui::new();
        ui.begin((640, 360), 1.0);
        host.frame(&mut ui, &Theme::dark(), 0.0);
        for v in ui.vertices() {
            assert!(v.pos[0] >= -1.0 && v.pos[0] <= 641.0, "{}", v.pos[0]);
            assert!(v.pos[1] <= 361.0, "{}", v.pos[1]);
        }
    }
}
