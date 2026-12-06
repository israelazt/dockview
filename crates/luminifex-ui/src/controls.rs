//! The live controls of the modes to play in (the viewer and the Creator): a
//! floating bar over the video. The Creator's has the buttons to record (clip,
//! record, microphone); the viewer's only what playing needs (volume, picture
//! of the game, readouts, full screen).
//!
//! Immediate mode: every frame [`Controls::frame`] reads the pointer, decides
//! what is hovered/pressed using the *previous* frame's hit rectangles,
//! emits [`Action`]s, and draws. The application applies the actions.

use std::collections::HashMap;
use std::f32::consts::TAU;

mod buttons;
mod camera;
mod consts;
mod interaction;
mod math;
mod pill;
mod take_strip;
#[cfg(test)]
mod tests;
mod tooltip;
mod widgets;

use consts::*;
pub use consts::{IDLE_HIDE_SECS, WHEEL_VOLUME_STEP};
use luminifex_domain::view::*;
use math::*;

use super::input::Pointer;
use super::stats_data::wrap_text;
use super::text::Weight;
use super::{Rect, TextStyle, Ui};
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::{Color, Theme};

/// Whether the bar has the buttons to record: only the Creator's does.
fn records(m: &Model) -> bool {
    m.mode == AppMode::Creator
}

/// Identifies an interactive (or occluding) region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Hit {
    Pill,
    Volume,
    Fullscreen,
    /// Bar button that saves the replay.
    ReplaySave,
    /// The length of the clip, beside that button: opens its selector.
    ReplayLength,
    /// The selector's buttons, and its background.
    LengthLess,
    LengthMore,
    LengthPopover,
    /// Bar button that starts or stops a recording.
    Record,
    /// Bar button that takes a screenshot.
    Capture,
    /// Bar button that takes a picture of the game.
    Still,
    /// Bar button that turns the microphone on or off.
    Mic,
    /// Bar button that shows or hides the camera's view.
    CameraView,
    /// The buttons under that view that move the delay, and the view itself.
    CameraLess,
    CameraMore,
    CameraPanel,
    /// Bar button that shows or hides the readouts.
    Hud,
    /// The strip over the Creator's bar: it only informs.
    TakeStrip,
}

impl Hit {
    /// Background regions only block clicks; they are not "buttons".
    fn is_widget(self) -> bool {
        !matches!(
            self,
            Hit::Pill | Hit::LengthPopover | Hit::TakeStrip | Hit::CameraPanel
        )
    }
}

pub struct Controls {
    always_visible: bool,
    visibility: f32,
    idle: f32,
    last_pos: Option<(f32, f32)>,
    hovered: Option<Hit>,
    pressed: Option<Hit>,
    /// Rectangles registered by the previous frame; later entries are on top.
    hits: Vec<(Hit, Rect)>,
    next_hits: Vec<(Hit, Rect)>,
    volume_track: Rect,
    /// The clip length selector is open above the bar.
    length_open: bool,
    /// Where the length chip was drawn (the selector opens over it).
    length_chip: Rect,
    /// Where the last frame left room for the camera's picture.
    picture: Option<Rect>,
    actions: Vec<Action>,
    animations: bool,
    /// Seconds since creation; drives the looping pulse.
    time: f32,
    /// Duration of the frame being processed.
    dt: f32,
    /// Smoothed (hover, pressed) amounts per widget, 0.0–1.0.
    amounts: HashMap<Hit, (f32, f32)>,
    /// The control the pointer is resting on, and for how long (seconds).
    tip_hit: Option<Hit>,
    tip_time: f32,
}

impl Controls {
    /// With `always_visible`, the controls never auto-hide (used by the
    /// interface preview).
    pub fn new(always_visible: bool) -> Self {
        Self {
            always_visible,
            visibility: if always_visible { 1.0 } else { 0.0 },
            idle: IDLE_HIDE_SECS,
            last_pos: None,
            hovered: None,
            pressed: None,
            hits: Vec::new(),
            next_hits: Vec::new(),
            volume_track: Rect::new(0.0, 0.0, 1.0, 1.0),
            length_open: false,
            length_chip: Rect::new(0.0, 0.0, 1.0, 1.0),
            picture: None,
            actions: Vec::new(),
            animations: true,
            time: 0.0,
            dt: 0.0,
            amounts: HashMap::new(),
            tip_hit: None,
            tip_time: 0.0,
        }
    }

    /// Turns motion on or off (off snaps every transition, honouring the
    /// Windows "show animations" setting).
    pub fn set_animations(&mut self, on: bool) {
        self.animations = on;
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Whether anything is currently drawn.
    pub fn is_visible(&self) -> bool {
        self.visibility > 0.01
    }

    /// Whether the pointer is over the pill (a button or its background), so
    /// that whatever is under the pill must not get it.
    pub fn over_controls(&self) -> bool {
        self.is_visible() && self.hovered.is_some()
    }

    /// Whether the pointer is over a clickable widget.
    pub fn wants_pointer(&self) -> bool {
        self.is_visible() && self.hovered.is_some_and(Hit::is_widget)
    }

    /// The controls are not part of the mode that is on: they vanish at once
    /// and nothing under the pointer belongs to them any more.
    pub fn hide(&mut self) {
        self.visibility = 0.0;
        self.picture = None;
        self.length_open = false;
        self.hits.clear();
        self.hovered = None;
        self.pressed = None;
    }

    /// Runs one frame: input, then drawing.
    pub fn frame(&mut self, ui: &mut Ui, model: &Model, pointer: &Pointer, dt: f32) {
        self.dt = dt;
        self.picture = None;
        if !records(model) {
            self.length_open = false;
        }
        self.time = (self.time + dt) % 3600.0;
        self.update_visibility(pointer, dt);
        if self.visibility <= 0.0 {
            self.length_open = false;
            self.hits.clear();
            self.hovered = None;
            self.pressed = None;
            self.draw_camera(ui, model);
            ui.set_opacity(1.0);
            return;
        }

        self.hovered = self.hit_at(pointer.pos);
        self.update_tooltip_timer(pointer);
        self.interact(model, pointer);

        ui.set_opacity(self.visibility);
        self.next_hits.clear();
        self.draw_pill(ui, model);
        self.draw_camera(ui, model);
        ui.set_opacity(self.visibility);
        self.draw_tooltip(ui, model);
        std::mem::swap(&mut self.hits, &mut self.next_hits);
        ui.set_opacity(1.0);
    }

    // --------------------------------------------------------------- tooltips

    // ------------------------------------------------------------ visibility

    fn update_visibility(&mut self, pointer: &Pointer, dt: f32) {
        let moved = pointer.pos.is_some() && pointer.pos != self.last_pos;
        self.last_pos = pointer.pos;
        let over_ui = self.hit_at(pointer.pos).is_some();

        if moved || pointer.just_pressed || pointer.wheel != 0.0 {
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }

        let keep =
            self.always_visible || self.idle < IDLE_HIDE_SECS || self.pressed.is_some() || over_ui;
        self.visibility = step_visibility(self.visibility, keep, dt);
    }

    // ----------------------------------------------------------------- input

    fn hit_at(&self, pos: Option<(f32, f32)>) -> Option<Hit> {
        let (x, y) = pos?;
        self.hits
            .iter()
            .rev()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(hit, _)| *hit)
    }

    /// Eases `current` towards `target`; snaps when animations are off.
    fn approach(&self, current: f32, target: f32, rate: f32) -> f32 {
        if self.animations {
            smooth(current, target, self.dt, rate)
        } else {
            target
        }
    }

    /// Updates and returns the smoothed (hover, pressed) amounts of `hit`.
    fn animate(&mut self, hit: Hit, hover: bool, press: bool) -> (f32, f32) {
        let (h, p) = self.amounts.get(&hit).copied().unwrap_or((0.0, 0.0));
        let h = self.approach(h, if hover { 1.0 } else { 0.0 }, HOVER_RATE);
        let p = self.approach(p, if press { 1.0 } else { 0.0 }, PRESS_RATE);
        self.amounts.insert(hit, (h, p));
        (h, p)
    }

    fn amounts(&mut self, hit: Hit) -> (f32, f32) {
        let (hover, press) = (self.is_hovered(hit), self.is_pressed(hit));
        self.animate(hit, hover, press)
    }

    fn is_hovered(&self, hit: Hit) -> bool {
        self.hovered == Some(hit)
    }

    fn is_pressed(&self, hit: Hit) -> bool {
        self.pressed == Some(hit) && self.hovered == Some(hit)
    }

    fn register(&mut self, hit: Hit, rect: Rect) {
        self.next_hits.push((hit, rect));
    }

    // --------------------------------------------------------------- drawing

    #[cfg(test)]
    pub(super) fn rect_of(&self, hit: Hit) -> Rect {
        self.hits
            .iter()
            .rev()
            .find(|(h, _)| *h == hit)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("{hit:?} was not drawn"))
    }
}
