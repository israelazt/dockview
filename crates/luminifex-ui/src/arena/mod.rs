//! The components of the Arena design (`docs/ARENA_PLAN.md`, §5.4): straight
//! rectangles, no shadows, the bar of 4 px for what is on.
//!
//! They know nothing of the screens of the program: they get a rectangle, texts
//! already translated, the theme and the state of the control, and draw.
//! Whoever calls them decides what a press does. A guard test keeps it so, so
//! this folder can move to a shared crate untouched.

pub mod autohide;
pub mod button;
pub mod fault;
pub mod field;
pub mod focus;
pub mod header;
pub mod list_row;
pub mod logo;
pub mod record_icon;
pub mod segmented;
pub mod slider;
pub mod status_dot;
pub mod switch;
pub mod toast;
pub mod type_scale;

use luminifex_domain::design::BAR;
use luminifex_domain::theme::Color;

use crate::fit::fit_text;
use crate::{Rect, Ui};
use type_scale::Type;

/// What a control looks like right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    /// The pointer is over it.
    pub hover: bool,
    /// The keyboard focus is on it (the outline is drawn inside it).
    pub focused: bool,
    /// It answers. A disabled control has the same fill, a dim text, no hover
    /// and no focus.
    pub enabled: bool,
}

impl State {
    pub const IDLE: Self = Self {
        hover: false,
        focused: false,
        enabled: true,
    };

    pub const fn hover(on: bool) -> Self {
        Self {
            hover: on,
            ..Self::IDLE
        }
    }

    /// The state with what a disabled control cannot have taken away.
    pub fn effective(self) -> Self {
        if self.enabled {
            self
        } else {
            Self {
                hover: false,
                focused: false,
                enabled: false,
            }
        }
    }
}

/// The bar of 4 px glued to the bottom edge of `r`, inside its height.
pub fn bar(ui: &mut Ui, r: Rect, color: Color) {
    ui.rect(Rect::new(r.x, r.y + r.h - BAR, r.w, BAR), 0.0, color);
}

/// The outline of the keyboard focus: 4 px, inside `r`.
pub fn focus_outline(ui: &mut Ui, r: Rect, color: Color) {
    ui.outline(r, luminifex_domain::design::FOCUS, color);
}

/// `text` centred in `r`, shortened with "…" to fit `max_w`. Returns the width drawn.
pub fn centered(ui: &mut Ui, r: Rect, text: &str, ty: Type, color: Color, max_w: f32) -> f32 {
    let shown = fit_text(ui, &ty.shown(text), ty.style, max_w);
    let (w, h) = ui.measure(&shown, ty.style);
    ui.text(
        &shown,
        r.x + (r.w - w) / 2.0,
        r.y + (r.h - h) / 2.0,
        ty.style,
        color,
    )
}

/// `text` at the left of `r` with `pad` before it, centred in height, shortened to fit.
pub fn left(ui: &mut Ui, r: Rect, pad: f32, text: &str, ty: Type, color: Color) -> f32 {
    let shown = fit_text(ui, &ty.shown(text), ty.style, (r.w - 2.0 * pad).max(0.0));
    let (_, h) = ui.measure(&shown, ty.style);
    ui.text(&shown, r.x + pad, r.y + (r.h - h) / 2.0, ty.style, color)
}

/// `MM:SS`, or `H:MM:SS` from one hour on.
pub fn clock_label(seconds: f32) -> String {
    let total = seconds.max(0.0) as u64;
    let (hours, minutes, secs) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use luminifex_domain::theme::Theme;

    pub fn ui() -> Ui {
        let mut ui = Ui::new();
        ui.begin((1440, 810), 1.0);
        ui
    }

    pub fn dark() -> Theme {
        Theme::dark()
    }

    /// Whether anything was drawn in `color`, however see-through.
    pub fn uses(ui: &Ui, color: Color) -> bool {
        ui.vertices()
            .iter()
            .any(|v| v.color[..3] == [color.r, color.g, color.b])
    }

    /// Whether a vertex lies outside `r`. Every quad has 2 px of padding for its
    /// soft edge, so there are 3 px of leeway.
    pub fn leaves(ui: &Ui, r: Rect) -> bool {
        ui.vertices().iter().any(|v| {
            v.pos[0] < r.x - 3.0
                || v.pos[0] > r.x + r.w + 3.0
                || v.pos[1] < r.y - 3.0
                || v.pos[1] > r.y + r.h + 3.0
        })
    }
}
