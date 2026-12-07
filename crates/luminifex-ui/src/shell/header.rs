//! The header of the window with what Luminifex says in it: the four modes and
//! the technical status, from the model. It draws, and turns clicks and the
//! keyboard into the change of mode or the press of a window button; what the
//! window buttons do is decided by the shell.

use luminifex_domain::brand::APP_NAME;
use luminifex_domain::broadcast::StreamState;
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::navigation::{AppMode, EncoderState};
use luminifex_domain::stats::Stats;
use luminifex_domain::view::{Action, Model};
use luminifex_domain::window_chrome::WindowButton;

use crate::arena::header::{self as arena_header, Content, Layout, Pointing};
use crate::input::Pointer;
use crate::logo::LOGO;
use crate::{Rect, Ui};

/// What the pointer and the window say about the buttons of the header.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ButtonState {
    pub hover: Option<WindowButton>,
    pub pressed: Option<WindowButton>,
    pub maximized: bool,
}

/// The index of a window button in the header.
fn button_index(button: WindowButton) -> usize {
    match button {
        WindowButton::Minimize => 0,
        WindowButton::Maximize => 1,
        WindowButton::Close => 2,
    }
}

/// The technical status, in a line, with only what is known.
pub fn status_text(model: &Model, stats: &Stats) -> String {
    let lang = model.lang;
    // Nothing to measure while the viewer has no picture.
    if model.mode == AppMode::Viewer && !crate::viewer::has_signal(model) {
        return tr(lang, Key::NavWaitingSignal).to_owned();
    }
    let mut parts: Vec<String> = Vec::new();
    if model.mode == AppMode::Studio {
        if stats.measured {
            parts.push(format!("{:.0} fps", stats.shown_fps));
            if let Some(ms) = stats.latency_ms {
                parts.push(format!("{ms:.1} ms"));
            }
        }
    } else {
        let nav = &model.nav;
        match nav.encoder {
            EncoderState::Unknown => {}
            EncoderState::Unavailable => parts.push(tr(lang, Key::NavEncoderNone).to_string()),
            state => {
                let word = tr(
                    lang,
                    if state == EncoderState::Active {
                        Key::NavEncoderActive
                    } else {
                        Key::NavEncoderReady
                    },
                );
                parts.push(if nav.encoder_name.is_empty() {
                    word.to_string()
                } else {
                    format!("{} {word}", nav.encoder_name)
                });
            }
        }
    }
    parts.push(format!(
        "{} {}",
        model.nav.drops_text(lang),
        tr(lang, Key::NavDrops)
    ));
    if model.nav.stream == StreamState::Live {
        parts.push(tr(lang, Key::NavLive).to_string());
    }
    parts.join(", ")
}

/// The header: its layout of the last frame, and what the pointer did.
#[derive(Debug, Default)]
pub struct Header {
    actions: Vec<Action>,
    pressed: Option<usize>,
    hover: Option<usize>,
    pressed_button: Option<WindowButton>,
    layout: Option<Layout>,
}

impl Header {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// A window button the keyboard pressed, to be carried out by the shell.
    pub fn take_window_button(&mut self) -> Option<WindowButton> {
        self.pressed_button.take()
    }

    /// Where the four links were drawn last, in logical pixels.
    pub fn link_rects(&self) -> Option<[crate::Rect; 4]> {
        self.layout.as_ref().map(|l| l.links)
    }

    /// Whether the pointer is over a link.
    pub fn wants_pointer(&self) -> bool {
        self.hover.is_some()
    }

    /// Draws the header across the top of a window `width` logical pixels
    /// wide. `pointer` is in window coordinates and only has a position while
    /// it is over the header.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        model: &Model,
        stats: &Stats,
        pointer: &Pointer,
        buttons: ButtonState,
        width: f32,
    ) {
        let lang = model.lang;
        let links = AppMode::ALL.map(|mode| tr(lang, mode.title()));
        let status = status_text(model, stats);
        let content = Content {
            logo: LOGO,
            brand: APP_NAME,
            links,
            active: AppMode::ALL
                .iter()
                .position(|m| *m == model.mode)
                .unwrap_or(0),
            status: &status,
            button_names: [
                tr(lang, Key::WindowMinimize),
                tr(
                    lang,
                    if buttons.maximized {
                        Key::WindowRestore
                    } else {
                        Key::WindowMaximize
                    },
                ),
                tr(lang, Key::WindowClose),
            ],
            maximized: buttons.maximized,
        };
        let layout = arena_header::layout(ui, &content, width);
        self.hover = pointer
            .pos
            .and_then(|(x, y)| layout.links.iter().position(|r| r.contains(x, y)));
        self.handle_clicks(pointer);
        let panel = if model.mode == AppMode::Viewer {
            model.theme.panel_viewer
        } else {
            model.theme.panel
        };
        let point = Pointing {
            link: self.hover,
            button: buttons.hover.map(button_index),
            pressed: buttons.pressed.map(button_index),
        };
        // Only the viewer and the Creator let the picture show between the
        // pieces; the other modes have a background of their own.
        // Over the viewer's picture the header floats; elsewhere it has the
        // background between its two pieces.
        if model.mode != AppMode::Viewer {
            let h = luminifex_domain::design::rem(4.0);
            ui.rect(Rect::new(0.0, 0.0, width, h), model.theme.bg);
        }
        arena_header::draw(ui, &model.theme, panel, &content, &layout, point);
        // The keyboard.
        for (i, mode) in AppMode::ALL.into_iter().enumerate() {
            if ui.focus.take_press(arena_header::LINK_ID + i as u32) {
                self.actions.push(Action::GoTo(mode));
            }
        }
        for (i, button) in [
            WindowButton::Minimize,
            WindowButton::Maximize,
            WindowButton::Close,
        ]
        .into_iter()
        .enumerate()
        {
            if ui.focus.take_press(arena_header::BUTTON_ID + i as u32) {
                self.pressed_button = Some(button);
            }
        }
        self.layout = Some(layout);
    }

    fn handle_clicks(&mut self, pointer: &Pointer) {
        if pointer.just_pressed {
            self.pressed = self.hover;
        }
        if pointer.just_released {
            if let (Some(pressed), Some(over)) = (self.pressed.take(), self.hover) {
                if pressed == over {
                    self.actions.push(Action::GoTo(AppMode::ALL[over]));
                }
            }
            self.pressed = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_model::model;

    fn stats() -> Stats {
        Stats {
            measured: true,
            shown_fps: 60.0,
            latency_ms: Some(3.2),
            ..Stats::default()
        }
    }

    fn draw(header: &mut Header, m: &Model, pointer: &Pointer) -> Ui {
        let mut ui = Ui::new();
        ui.begin((1440, 400), 1.0);
        header.frame(
            &mut ui,
            m,
            &stats(),
            pointer,
            ButtonState::default(),
            1440.0,
        );
        ui
    }

    fn centre_of(header: &Header, mode: usize) -> (f32, f32) {
        header.link_rects().unwrap()[mode].center()
    }

    fn click(header: &mut Header, m: &Model, mode: usize) {
        draw(header, m, &Pointer::default());
        let at = centre_of(header, mode);
        let mut p = Pointer {
            pos: Some(at),
            ..Pointer::default()
        };
        draw(header, m, &p);
        p.press();
        draw(header, m, &p);
        p.end_frame();
        p.release();
        draw(header, m, &p);
    }

    #[test]
    fn clicking_a_link_goes_to_its_mode() {
        let m = model();
        for (i, mode) in AppMode::ALL.into_iter().enumerate() {
            let mut header = Header::new();
            click(&mut header, &m, i);
            assert_eq!(header.take_actions(), vec![Action::GoTo(mode)]);
        }
    }

    #[test]
    fn a_press_that_ends_elsewhere_goes_nowhere() {
        let m = model();
        let mut header = Header::new();
        draw(&mut header, &m, &Pointer::default());
        let mut p = Pointer {
            pos: Some(centre_of(&header, 1)),
            ..Pointer::default()
        };
        draw(&mut header, &m, &p);
        p.press();
        draw(&mut header, &m, &p);
        p.end_frame();
        p.pos = Some(centre_of(&header, 2));
        p.release();
        draw(&mut header, &m, &p);
        assert!(header.take_actions().is_empty());
    }

    #[test]
    fn the_status_says_what_the_model_says_and_omits_what_is_unknown() {
        let mut m = model();
        m.mode = AppMode::Viewer;
        m.nav.encoder = EncoderState::Ready;
        m.nav.encoder_name = "NVENC".into();
        m.nav.drops_per_sec = 0.0;
        m.lang = luminifex_domain::i18n::Lang::Es;
        assert_eq!(status_text(&m, &stats()), "NVENC listo, 0 pérdidas/s");
        m.nav.encoder = EncoderState::Unknown;
        assert_eq!(status_text(&m, &stats()), "0 pérdidas/s");
        m.nav.encoder = EncoderState::Unavailable;
        assert_eq!(status_text(&m, &stats()), "Sin codificador, 0 pérdidas/s");
        m.nav.stream = StreamState::Live;
        assert!(status_text(&m, &stats()).ends_with(", en directo"));
    }

    #[test]
    fn the_studio_shows_the_figures_of_the_picture() {
        let mut m = model();
        m.mode = AppMode::Studio;
        m.lang = luminifex_domain::i18n::Lang::Es;
        assert_eq!(status_text(&m, &stats()), "60 fps, 3.2 ms, 0 pérdidas/s");
        let unmeasured = Stats::default();
        assert_eq!(status_text(&m, &unmeasured), "0 pérdidas/s");
    }
}
