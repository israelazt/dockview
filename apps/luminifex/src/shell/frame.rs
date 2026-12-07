//! Drawing the window's own frame: the header, over everything else.

use luminifex_ui::input::Pointer;
use luminifex_ui::shell::header::{ButtonState, Header};
use luminifex_ui::Ui;

use luminifex_domain::stats::Stats;
use luminifex_domain::view::Model;
use luminifex_domain::window_chrome::Chrome;

/// The pieces of the frame and what they need to know about the pointer.
pub struct Parts<'a> {
    pub header: &'a mut Header,
    /// The pointer in window coordinates, only while it is over the header.
    pub pointer: &'a Pointer,
    pub buttons: ButtonState,
    pub stats: &'a Stats,
}

/// Draws the frame. `scale` is the interface scale; the frame is not drawn in
/// full screen (it has no height then).
pub fn draw(ui: &mut Ui, model: &Model, chrome: &Chrome, parts: Parts<'_>, scale: f32) {
    if chrome.header_height() <= 0.0 {
        return;
    }
    ui.set_inset_left(0.0);
    ui.set_inset_top(0.0);
    let width = chrome.size.0 as f32 / scale.max(0.1);
    parts
        .header
        .frame(ui, model, parts.stats, parts.pointer, parts.buttons, width);
}
