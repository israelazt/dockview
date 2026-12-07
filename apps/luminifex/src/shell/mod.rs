//! The window and everything that lives in it: the video renderer, the
//! interface, the pointer and the cursor. It feeds the application core what
//! happens (frames, keys, clicks, ticks) and draws what the core shows.

mod camera_view;
mod capture;
mod cursor;
mod events;
mod frame;
mod keys;
mod pointer;
mod screenshot;
mod studio;
mod window;

pub mod fs_motion;
pub mod hand_over;
pub mod helpers;
pub mod host;
pub mod picture;
pub mod present;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use luminifex_core::Core;
use luminifex_domain::chrome_input::{ChromeInput, WindowCommand};
use luminifex_domain::i18n;
use luminifex_domain::presenter::Presenter;
use luminifex_domain::window_chrome::{Chrome, Zone};
use luminifex_ui::arena::toast::{ToastHost, ToastKind};
use luminifex_ui::canvas_bar::CanvasBar;
use luminifex_ui::hud::Hud;
use luminifex_ui::input::Pointer;
use luminifex_ui::scene_editor::SceneEditor;
use luminifex_ui::source_picker::SourcePicker;
use luminifex_ui::studio::{Scope, StudioPanel, StudioSection};
use luminifex_ui::Ui;
use winit::window::{CursorIcon, Window};

use crate::os::system_animations_enabled;
use helpers::filter_for;
use host::{HostRequest, HostShared};
use present::{report_startup_failure, toast_for, StartupFailure};

/// How long the event loop waits for a new frame before checking events.
const FRAME_WAIT: Duration = Duration::from_millis(4);
/// How often the application is ticked while the window is hidden in the tray
/// (the hotkey and the icon are polled then).
const HIDDEN_TICK: Duration = Duration::from_millis(50);
/// How long to wait before trying to rebuild a renderer that could not be built.
const GRAPHICS_RETRY: Duration = Duration::from_secs(1);
/// Frames to render before a `--screenshot` is taken.
const SCREENSHOT_AFTER_FRAMES: u64 = 8;

pub struct Shell {
    core: Core,
    /// What the core may ask about the window, and what it asked for.
    host: Rc<RefCell<HostShared>>,
    window: Option<Window>,
    /// The window's graphics (the video and the interface on top).
    presenter: Option<Box<dyn Presenter>>,
    ui: Ui,
    ui_scale: f32,
    exit_requested: bool,
    /// The program could not start (see `fail_startup`).
    failed: bool,
    /// The viewer's own pieces.
    viewer: luminifex_ui::viewer::Viewer,
    /// The Creator's tiles and footer.
    creator: luminifex_ui::creator::Creator,
    /// The Studio's footer.
    studio_footer: luminifex_ui::studio::footer::Footer,
    pointer: Pointer,
    last_frame: Instant,
    /// When a picture of the video was last drawn (for the preset's rate cap).
    last_video_shown: Instant,
    /// When the renderer was last rebuilt after losing the device.
    last_graphics_try: Instant,
    /// The window was maximized when it went to full screen: it is maximized
    /// again when it leaves.
    maximized_before_fullscreen: bool,
    /// When full screen last put itself above the other windows.
    last_on_top: Instant,
    /// When the game last gave a picture to show.
    last_video: Instant,
    /// Going to full screen and back, in motion (see `fs_motion`).
    motion: fs_motion::FullscreenMotion,
    /// Where the picture was on the desktop in the last frame at rest (physical
    /// pixels): where the motion starts from.
    video_desktop: luminifex_domain::layout::Rect,
    /// A frame has been drawn: from then on full screen is animated.
    rendered_any: bool,
    needs_redraw: bool,
    cursor_icon: CursorIcon,
    /// The layer editor over the picture, and the keys that modify its drags.
    scene_editor: SceneEditor,
    /// The window is hidden: Luminifex is only in the tray.
    hidden: bool,
    edit_mods: luminifex_domain::layer_edit::Modifiers,
    /// Ctrl is held (it turns letters into chords).
    ctrl: bool,
    cursor_hidden: bool,
    animations: bool,
    /// The transition bar under the video in the Studio mode.
    canvas_bar: CanvasBar,
    /// The Settings mode.
    settings_page: luminifex_ui::settings::SettingsPage,
    /// The side panel of the Studio mode.
    studio: StudioPanel,
    /// The column on the left of the video with the scenes and the sources,
    /// only in a wide window (otherwise the panel lists them).
    side: StudioPanel,
    /// The tabs and the status under the title bar.
    header: luminifex_ui::shell::header::Header,
    /// Where the links of the header were drawn (physical pixels).
    header_links: [luminifex_domain::layout::Rect; 4],
    /// The readouts over the picture in the viewer.
    hud: Hud,
    /// The list of sources that opens under the source card of the readouts.
    source_picker: SourcePicker,
    /// The readouts are fading in or out (so frames keep being drawn).
    hud_moving: bool,
    /// How far the Studio panel was out when the frame was drawn.
    studio_openness: f32,
    toasts: ToastHost,
    /// What the pointer is doing to the window's own frame (its buttons, its
    /// edges and its bar).
    chrome_input: ChromeInput,
    /// Where the pointer is, in physical pixels (the frame works in those).
    cursor_phys: Option<(f32, f32)>,
    /// The press that is going on began on the frame, so the content never saw it.
    chrome_held: bool,
    /// A window button the keyboard pressed, to carry out with the event loop.
    pending_window_button: Option<luminifex_domain::window_chrome::WindowButton>,
    /// When the shell started: the clock the double click is measured on.
    started: Instant,
}

impl Shell {
    pub fn new(core: Core, host: Rc<RefCell<HostShared>>) -> Self {
        let preview = core.cli().ui_preview;
        // Screenshots must show the settled state, not a mid-transition frame.
        let animations = core.cli().screenshot.is_none() && system_animations_enabled();
        let mut settings_page = luminifex_ui::settings::SettingsPage::new();
        settings_page.set_animations(animations);
        let mut studio = StudioPanel::with_scope(Scope::Main);
        studio.set_animations(animations);
        let mut side = StudioPanel::with_scope(Scope::Side);
        side.set_animations(animations);
        // The column shows both lists open from the start.
        side.unfold(StudioSection::Sources);
        side.unfold(StudioSection::Scenes);
        let section = core.cli().studio_section.clone();
        if let Some(section) = section.as_deref().and_then(StudioSection::from_name) {
            studio.unfold(section);
            side.unfold(section);
        }
        Self {
            core,
            host,
            window: None,
            presenter: None,
            ui: Ui::new(),
            ui_scale: 1.0,
            exit_requested: false,
            failed: false,
            viewer: luminifex_ui::viewer::Viewer::with_always(preview),
            creator: luminifex_ui::creator::Creator::with_always(preview),
            studio_footer: luminifex_ui::studio::footer::Footer::new(),
            pointer: Pointer::default(),
            last_frame: Instant::now(),
            last_video_shown: Instant::now(),
            last_graphics_try: Instant::now(),
            maximized_before_fullscreen: false,
            last_on_top: Instant::now(),
            last_video: Instant::now(),
            motion: fs_motion::FullscreenMotion::default(),
            video_desktop: luminifex_domain::layout::Rect {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            },
            rendered_any: false,
            needs_redraw: true,
            cursor_icon: CursorIcon::Default,
            scene_editor: SceneEditor::new(),
            hidden: false,
            edit_mods: Default::default(),
            ctrl: false,
            cursor_hidden: false,
            animations,
            canvas_bar: CanvasBar::new(),
            settings_page,
            studio,
            side,
            header: luminifex_ui::shell::header::Header::new(),
            header_links: luminifex_domain::window_chrome::NO_LINKS,
            hud: Hud::new(),
            source_picker: SourcePicker::new(),
            hud_moving: false,
            studio_openness: 0.0,
            toasts: ToastHost::new(),
            chrome_input: ChromeInput::default(),
            cursor_phys: None,
            chrome_held: false,
            pending_window_button: None,
            started: Instant::now(),
        }
    }

    /// The window's own frame as it is now (physical pixels).
    pub(super) fn chrome(&self) -> Chrome {
        let (size, maximized) = self.window.as_ref().map_or(((1, 1), false), |w| {
            let size = w.inner_size();
            ((size.width, size.height), w.is_maximized())
        });
        Chrome {
            size,
            scale: self.ui_scale,
            maximized,
            fullscreen: self.motion.layout_fullscreen(),
            links: self.header_links,
        }
    }

    /// Carries out what the frame's buttons, bar or edges asked of the window.
    pub(super) fn run_window_command(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        command: WindowCommand,
    ) {
        let Some(window) = &self.window else {
            return;
        };
        match command {
            WindowCommand::Minimize => window.set_minimized(true),
            WindowCommand::ToggleMaximize => window.set_maximized(!window.is_maximized()),
            WindowCommand::Close => self.request_close(event_loop),
            WindowCommand::Drag => {
                let _ = window.drag_window();
            }
            WindowCommand::Resize(edge) => {
                let _ = window.drag_resize_window(cursor::resize_direction(edge));
            }
            WindowCommand::Menu => {
                if let Some((x, y)) = self.cursor_phys {
                    window.show_window_menu(winit::dpi::PhysicalPosition::new(
                        f64::from(x),
                        f64::from(y),
                    ));
                }
            }
        }
        self.needs_redraw = true;
    }

    /// The window was asked to close: to the tray, or the end of the program.
    pub(super) fn request_close(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.core.save_settings();
        if self.core.keeps_in_tray() {
            // The icon in the tray brings it back; the hotkey keeps working.
            self.hide_window();
        } else {
            event_loop.exit();
        }
    }

    /// Shows the log file in the file manager when Settings asked for it.
    pub(super) fn open_log_if_asked(&mut self) {
        if self.settings_page.take_log_request() {
            if let Some(path) = crate::os::default_log_path() {
                crate::os::reveal_file(&path);
            }
        }
    }

    /// Keeps where the header drew its links (physical pixels) for the next
    /// frame's hit tests.
    pub(super) fn store_header_links(&mut self, scale: f32) {
        if let Some(links) = self.header.link_rects() {
            self.header_links = links.map(|r| luminifex_domain::layout::Rect {
                x: r.x * scale,
                y: r.y * scale,
                w: r.w * scale,
                h: r.h * scale,
            });
        }
    }

    /// The pointer as the header sees it: in window coordinates, and only
    /// while it is over the header's links.
    pub(super) fn header_pointer(&self, chrome: &Chrome) -> Pointer {
        let over = self
            .cursor_phys
            .is_some_and(|(x, y)| chrome.zone_at(x, y) == Zone::Nav);
        Pointer {
            pos: if over && !self.chrome_held {
                self.pointer.pos
            } else {
                None
            },
            ..self.pointer
        }
    }

    /// The pointer as the content sees it: below the header, and gone while it
    /// is over the frame (the header, its buttons or a resize edge).
    pub(super) fn content_pointer(&self, chrome: &Chrome) -> Pointer {
        let over_frame = self
            .cursor_phys
            .is_some_and(|(x, y)| chrome.zone_at(x, y) != Zone::Content);
        let viewer = self.core.mode() == luminifex_domain::navigation::AppMode::Viewer;
        let top = if viewer {
            0.0
        } else {
            chrome.header_height() / self.ui_scale.max(0.1)
        };
        Pointer {
            pos: if over_frame || self.chrome_held {
                None
            } else {
                self.pointer.pos.map(|(x, y)| (x, y - top))
            },
            ..self.pointer
        }
    }

    /// Whether the program could not start; the caller then exits with an
    /// error code.
    pub fn failed(&self) -> bool {
        self.failed
    }

    /// The window or Direct3D could not start: tells the user and stops.
    pub(super) fn fail_startup(&mut self, failure: StartupFailure, detail: &str) {
        self.failed = true;
        let silent = self.core.cli().screenshot.is_some();
        report_startup_failure(self.core.lang(), failure, detail, silent);
    }

    /// Full screen was asked for or left: animated once the window has
    /// shown something (at start-up it is at once).
    fn begin_fullscreen(&mut self, on: bool) {
        let animate = self.animations && self.rendered_any && self.window.is_some();
        if let Some(change) = self.motion.request(on, animate, self.video_desktop) {
            self.set_window_fullscreen(change == fs_motion::Change::Enter);
        }
    }

    /// Enters or leaves full screen, taking care of the maximized state.
    fn set_window_fullscreen(&mut self, on: bool) {
        let Some(window) = &self.window else {
            return;
        };
        let plan =
            helpers::fullscreen_plan(on, window.is_maximized(), self.maximized_before_fullscreen);
        self.maximized_before_fullscreen = plan.remember_maximized;
        if plan.unmaximize_first {
            window.set_maximized(false);
        }
        crate::os::set_window_frame(window, on);
        window.set_fullscreen(on.then_some(winit::window::Fullscreen::Borderless(None)));
        if plan.maximize_after {
            window.set_maximized(true);
        }
    }

    /// Does what the core asked of the window since the last call.
    fn apply_host_requests(&mut self) {
        let requests = std::mem::take(&mut self.host.borrow_mut().requests);
        for request in requests {
            match request {
                HostRequest::Fullscreen(on) => self.begin_fullscreen(on),
                HostRequest::Preset(preset) => {
                    if let Some(presenter) = self.presenter.as_mut() {
                        presenter.set_filter(filter_for(preset));
                    }
                }
                HostRequest::Redraw => self.needs_redraw = true,
                HostRequest::Capture(mode) => self.start_capture(mode),
                HostRequest::ShowWindow => self.show_window(),
                HostRequest::Quit => {
                    self.core.save_settings();
                    self.exit_requested = true;
                }
            }
        }
    }

    /// Tells the core what it may ask about the window.
    fn refresh_host_info(&mut self) {
        let mut shared = self.host.borrow_mut();
        if let Some(window) = &self.window {
            let size = window.inner_size();
            shared.window_size = (size.width, size.height);
            shared.monitor_name = window.current_monitor().and_then(|m| m.name());
            shared.monitor_hz = window
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz())
                .map(|mhz| mhz as f32 / 1000.0);
        }
        shared.gpu_ms = self.presenter.as_ref().and_then(|p| p.gpu_ms());
    }

    /// Shows what the core says happened.
    fn show_events(&mut self) {
        for event in self.core.take_events() {
            let (key, kind) = toast_for(event);
            self.toast(key, kind);
        }
    }

    fn toast(&mut self, key: i18n::Key, kind: ToastKind) {
        let lang = self.core.lang();
        let creator = self.core.mode() == luminifex_domain::navigation::AppMode::Creator;
        self.toasts.show(i18n::tr(lang, key), kind, creator);
        self.needs_redraw = true;
    }
}
