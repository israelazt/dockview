//! The Windows implementation of [`super`].

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering};

use luminifex_domain::i18n::Lang;
use luminifex_domain::presenter::{PresentError, Presenter};
use luminifex_domain::snap::SnapJob;
use luminifex_platform::presenter::D3dPresenter;
use luminifex_platform::screen_io::{local_time as clock, pictures_screenshots_folder};
use luminifex_platform::{clips, log_file};
use windows::core::{BOOL, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, SetWindowDisplayAffinity, SetWindowPos, SystemParametersInfoW, HWND_TOPMOST,
    MB_ICONERROR, MB_OK, MSG, SPI_GETCLIENTAREAANIMATION, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WDA_EXCLUDEFROMCAPTURE,
    WDA_NONE, WM_CLOSE,
};
use winit::dpi::PhysicalSize;
use winit::error::EventLoopError;
use winit::event_loop::EventLoop;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Icon, Window, WindowAttributes, WindowLevel};

use super::NativeWindow;

fn hwnd_of(window: NativeWindow) -> HWND {
    HWND(window.0 as *mut c_void)
}

/// The window another program asked to close, or 0.
static OUTSIDE_CLOSE: AtomicIsize = AtomicIsize::new(0);

/// The event loop, which notes the requests to close that come from outside.
///
/// Another program (the Fexarium installer, before an update) posts `WM_CLOSE`,
/// so it passes through the queue. Alt+F4, the taskbar and the system menu make
/// Windows send it directly to the window, past the queue.
pub fn new_event_loop() -> Result<EventLoop<()>, EventLoopError> {
    use winit::platform::windows::EventLoopBuilderExtWindows;
    let mut builder = EventLoop::builder();
    builder.with_msg_hook(|message| {
        // SAFETY: winit passes the `MSG` it just took from the queue.
        let message = unsafe { &*message.cast::<MSG>() };
        if message.message == WM_CLOSE {
            OUTSIDE_CLOSE.store(message.hwnd.0 as isize, Ordering::SeqCst);
        }
        false
    });
    builder.build()
}

/// Whether the pending close of `window` was asked by another program.
pub fn take_outside_close(window: NativeWindow) -> bool {
    OUTSIDE_CLOSE
        .compare_exchange(window.0, 0, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
}

/// The native handle of `window`.
pub fn native_window(window: &Window) -> Option<NativeWindow> {
    match window.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => Some(NativeWindow(h.hwnd.get())),
        _ => None,
    }
}

/// The graphics for `window`, as big as it is now.
pub fn create_presenter(window: &Window) -> Result<Box<dyn Presenter>, PresentError> {
    let Some(native) = native_window(window) else {
        return Err(PresentError::new("the window has no Win32 handle"));
    };
    let size = window.inner_size();
    D3dPresenter::new(hwnd_of(native), size.width, size.height)
        .map(|p| Box::new(p) as Box<dyn Presenter>)
}

/// What the window is made like: no system title bar (the program draws its
/// own), but the shadow Windows gives a window with a frame.
pub fn style_window(attributes: WindowAttributes) -> WindowAttributes {
    use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
    // The icon `build.rs` puts in the program, for Alt+Tab and the taskbar, at
    // 32 px: up to that size it holds the simplified drawing of the brand. A
    // build without the resource compiler has none, and goes on without it.
    let icon = Icon::from_resource(1, Some(PhysicalSize::new(32, 32))).ok();
    attributes
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_window_icon(icon.clone())
        .with_taskbar_icon(icon)
}

/// The frame Windows puts around the window. In a window: rounded corners, the
/// thin border and the shadow. In full screen: none of it, so the picture covers
/// the screen to the last pixel (the shadow of an undecorated window moves the
/// drawing area one pixel down, and the desktop shows through). Full screen also
/// stays on top of the other windows (see [`keep_on_top`]).
pub fn set_window_frame(window: &Window, fullscreen: bool) {
    use windows::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_DONOTROUND, DWMWCP_ROUND,
    };
    use winit::platform::windows::WindowExtWindows;

    window.set_undecorated_shadow(!fullscreen);
    window.set_window_level(if fullscreen {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    });
    let Some(native) = native_window(window) else {
        return;
    };
    let hwnd = hwnd_of(native);
    let (corners, border) = if fullscreen {
        (DWMWCP_DONOTROUND, DWMWA_COLOR_NONE)
    } else {
        (DWMWCP_ROUND, DWMWA_COLOR_DEFAULT)
    };
    set_dwm_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corners);
    set_dwm_attribute(hwnd, DWMWA_BORDER_COLOR, &border);
}

/// Puts the window back above every other one, without giving it the focus: a
/// topmost window opened later goes above it. winit only applies a level that
/// changes, so this asks Windows itself.
pub fn keep_on_top(window: &Window) {
    let Some(native) = native_window(window) else {
        return;
    };
    // SAFETY: a plain call on our own live window; it only changes its z-order.
    unsafe {
        let _ = SetWindowPos(
            hwnd_of(native),
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

fn set_dwm_attribute<T>(
    hwnd: HWND,
    attribute: windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE,
    value: &T,
) {
    use windows::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    // SAFETY: the pointer refers to a live value and the size given is its own;
    // older Windows versions just do not know the attribute.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            attribute,
            (value as *const T).cast::<c_void>(),
            std::mem::size_of::<T>() as u32,
        );
    }
}

/// The name of the graphics API the window draws with.
#[allow(dead_code)]
pub fn renderer_name() -> &'static str {
    "D3D11"
}

/// Whether Windows allows UI animations ("Show animations in Windows").
pub fn system_animations_enabled() -> bool {
    let mut enabled = BOOL(1);
    // SAFETY: the out-pointer refers to a live BOOL, as SPI_GETCLIENTAREAANIMATION requires.
    let result = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut enabled as *mut BOOL).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    result.map_or(true, |()| enabled.as_bool())
}

/// Hides (or shows again) the window from screen captures.
pub fn exclude_from_capture(window: NativeWindow, on: bool) {
    let affinity = if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE };
    // SAFETY: a plain call on our own window; it fails harmlessly on Windows
    // versions that do not support it.
    unsafe {
        let _ = SetWindowDisplayAffinity(hwnd_of(window), affinity);
    }
}

/// The text on the clipboard, for pasting.
pub fn clipboard_text() -> Option<String> {
    luminifex_platform::clipboard_text::read()
}

/// Lets the user pick a folder, starting at `start`.
pub fn pick_folder(owner: Option<NativeWindow>, start: &Path) -> Option<PathBuf> {
    clips::pick_folder(owner.map(hwnd_of), start)
}

/// Shows `path` in the file manager, selected.
pub fn reveal_file(path: &Path) {
    clips::reveal_file(path);
}

/// A box with an error, for when the program cannot even open its window.
pub fn show_error_box(title: &str, text: &str) {
    // SAFETY: a plain call with strings that outlive it and no owner window.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            &HSTRING::from(title),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// Where the log is written.
pub fn default_log_path() -> Option<PathBuf> {
    log_file::default_log_path()
}

/// Takes the screenshot `job` asks for (after its delay): what was done, or
/// `snap_service::CANCELLED`.
pub fn take_screenshot(job: &SnapJob, lang: Lang) -> Result<String, String> {
    crate::snap::take(job, lang)
}

/// The folder screenshots go to unless the user chose another.
pub fn screenshots_folder() -> Option<PathBuf> {
    pictures_screenshots_folder()
}

/// The local date and time, `((year, month, day), (hour, minute, second))`.
pub fn local_time() -> ((u16, u16, u16), (u16, u16, u16)) {
    clock()
}
