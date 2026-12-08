//! The composition root: reads the command line, finds the devices, creates the
//! real adapters, gives them to the application core and runs the event loop.

use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use std::sync::Arc;

use luminifex_core::cli::Cli;
use luminifex_core::{Core, Ports};
use luminifex_domain::frame::FrameSlot;
use luminifex_domain::ports::StatsSink;
use luminifex_domain::settings::{AppSettings, SettingsStore};
use luminifex_platform::capture_hotkey::PlatformCaptureHotkeys;
use luminifex_platform::dictifex::Dictifex;
use luminifex_platform::live_stream::PlatformStream;
use luminifex_platform::perf::PlatformSystem;
use luminifex_platform::replay_machine::PlatformReplay;
use luminifex_platform::secrets::{secrets_dir, DpapiSecrets};
use luminifex_platform::settings_store::FileSettingsStore;
use luminifex_platform::source_machine::PlatformSources;
use luminifex_platform::stats_log::StatsLog;
use luminifex_platform::system_lang::detect_system_lang;
use luminifex_platform::tray::PlatformTrayHost;
use winit::event_loop::ControlFlow;

use crate::shell::host::{HostShared, ShellHost};
use crate::shell::present::{report_startup_failure, StartupFailure};
use crate::shell::Shell;

/// The real machine, once it has listed the devices (which can take a moment).
fn devices_listed() -> PlatformSources {
    let sources = PlatformSources::new();
    luminifex_domain::log_info!("devices listed");
    sources
}

/// Reads the command line, finds the devices and runs the event loop.
pub fn run() {
    // A window program has no console; from a terminal, use that terminal's.
    luminifex_platform::console::attach_parent_console();
    let parsed = Cli::parse(std::env::args().skip(1));
    // Answered before anything else: the installer reads this one line, and
    // asking for it must leave nothing behind.
    if parsed.as_ref().is_ok_and(|cli| cli.version) {
        let _ = writeln!(std::io::stdout(), "luminifex {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    // The log comes next, so whatever goes wrong afterwards is written down.
    luminifex_platform::log_file::install_default(true);
    luminifex_domain::log_info!("Luminifex {} starting", env!("CARGO_PKG_VERSION"));
    let slot = Arc::new(FrameSlot::new());
    let cli = match parsed {
        Ok(cli) => cli,
        Err(e) => {
            luminifex_domain::log_error!("luminifex: {e}");
            std::process::exit(2);
        }
    };

    // A screenshot from the command line: take it and leave, with no window.
    if let Some(job) = &cli.snap {
        if !luminifex_domain::snap::ENABLED {
            luminifex_domain::log_error!("snap: the screenshot tool is turned off");
            std::process::exit(2);
        }
        std::process::exit(crate::snap::run(job));
    }

    let event_loop = match crate::os::new_event_loop() {
        Ok(l) => l,
        Err(e) => {
            luminifex_domain::log_error!("could not create event loop: {e}");
            report_startup_failure(
                detect_system_lang(),
                StartupFailure::Window,
                &e.to_string(),
                cli.screenshot.is_some(),
            );
            std::process::exit(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);

    // The preview must look the same on every machine: ignore saved settings.
    let store = FileSettingsStore::at_default_location();
    let saved = if cli.ui_preview {
        AppSettings::default()
    } else {
        store.load()
    };
    let host = Rc::new(RefCell::new(HostShared::default()));
    let ports = Ports {
        settings: Box::new(store),
        replay: Box::new(PlatformReplay),
        sources: Box::new(devices_listed()),
        system: Arc::new(PlatformSystem::new()),
        stats_sink: cli
            .log_stats
            .as_deref()
            .and_then(|path| StatsLog::create(path).ok())
            .map(|log| Box::new(log) as Box<dyn StatsSink>),
        host: Box::new(ShellHost::new(Rc::clone(&host))),
        capture_hotkeys: Box::new(PlatformCaptureHotkeys),
        tray: Box::new(PlatformTrayHost),
        stream: Box::new(PlatformStream),
        stills: Arc::new(luminifex_platform::screen_io::PlatformScreen),
        secrets: Box::new(DpapiSecrets::new(
            secrets_dir().unwrap_or_else(|| std::path::PathBuf::from("secrets")),
        )),
        voice: Box::new(Dictifex::new()),
    };
    let core = Core::new(slot, saved, ports, cli, detect_system_lang());
    luminifex_domain::log_info!("application ready");
    let mut shell = Shell::new(core, host);
    if let Err(e) = event_loop.run_app(&mut shell) {
        luminifex_domain::log_error!("event loop error: {e}");
    }
    if shell.failed() {
        std::process::exit(1);
    }
}
