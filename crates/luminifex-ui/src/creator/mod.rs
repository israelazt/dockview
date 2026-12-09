//! The Creator: three tiles (console, camera, microphone) and the footer with
//! what starts a take. The pictures are drawn by the renderer under the
//! interface, in the rectangles of the views; this only leaves them free and
//! draws the bars, lists and bands around them.

mod devices;
mod footer;
mod fullscreen;
pub mod layout;
pub mod mic_choice;
mod tiles;

use std::collections::VecDeque;

use luminifex_domain::camera::vertical_guide;
use luminifex_domain::i18n::Key;
use luminifex_domain::theme::Theme;
use luminifex_domain::view::{Action, Model};

use crate::arena::autohide::Autohide;
use crate::input::Pointer;
use crate::{Rect, Ui};

#[cfg(test)]
use footer::save_help;
pub use layout::{layout as place, Layout};

/// Levels of the microphone kept for its bars.
const HISTORY: usize = 64;

/// A tile of the Creator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Console,
    Camera,
    Mic,
}

/// Where the renderer must put the pictures, in logical pixels of the room
/// under the header.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Views {
    pub console: Option<Rect>,
    pub camera: Option<Rect>,
}

/// The two lines of the 9:16 box over the camera's picture.
fn draw_guide(ui: &mut Ui, t: &Theme, picture: Rect) {
    let (left, width) = vertical_guide(picture.w, picture.h);
    let color = t.accent.with_alpha(0.7);
    for x in [left, left + width - 1.0] {
        ui.rect(Rect::new(picture.x + x, picture.y, 1.0, picture.h), color);
    }
}

#[derive(Debug, Default)]
pub struct Creator {
    actions: Vec<Action>,
    notices: Vec<Key>,
    levels: VecDeque<f32>,
    picking: Option<Which>,
    pressed: Option<u32>,
    areas: Vec<Rect>,
    views: Views,
    /// Full screen: the layer that hides.
    hide: Autohide,
    last_pos: Option<(f32, f32)>,
    always: bool,
    /// The last frame was the layer over the game.
    over: bool,
}

impl Creator {
    pub fn new() -> Self {
        Self::default()
    }

    /// With `always`, the layer over the game never hides (preview).
    pub fn with_always(always: bool) -> Self {
        Self {
            always,
            ..Self::default()
        }
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Notices to show (the sources cannot change while recording).
    pub fn take_notices(&mut self) -> Vec<Key> {
        std::mem::take(&mut self.notices)
    }

    pub fn wants_pointer(&self, pos: Option<(f32, f32)>) -> bool {
        pos.is_some_and(|(x, y)| self.areas.iter().any(|r| r.contains(x, y)))
    }

    /// Where the pictures went in the last frame.
    pub fn views(&self) -> Views {
        self.views
    }

    /// Whether the layer over the game is on screen (always, outside full
    /// screen, where the tiles never hide).
    pub fn is_visible(&self) -> bool {
        self.over && self.hide.is_visible()
    }

    pub fn picking(&self) -> Option<Which> {
        self.picking
    }

    /// A click on `r`: down and up over it. `id` tells presses apart.
    fn clicked(&mut self, id: u32, r: Rect, p: &Pointer) -> bool {
        let inside = p.pos.is_some_and(|(x, y)| r.contains(x, y));
        if p.just_pressed && inside {
            self.pressed = Some(id);
        }
        if p.just_released && self.pressed == Some(id) {
            self.pressed = None;
            return inside;
        }
        false
    }

    pub fn frame(&mut self, ui: &mut Ui, m: &Model, pointer: &Pointer, dt: f32) {
        self.areas.clear();
        self.views = Views::default();
        self.over = m.fullscreen;
        if m.fullscreen {
            fullscreen::draw(self, ui, m, pointer, dt);
            return;
        }
        let (w, h) = ui.logical_size();
        let l = layout::layout(w, h);
        self.levels.push_back(m.mic.level.clamp(0.0, 1.0));
        while self.levels.len() > HISTORY {
            self.levels.pop_front();
        }
        tiles::draw_all(self, ui, m, pointer, &l);
        tiles::footer(self, ui, m, pointer, &l);
    }
}

#[cfg(test)]
mod tests;
